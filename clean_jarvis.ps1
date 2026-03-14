# clean_jarvis.ps1 — Анализ и очистка проекта Jarvis
param(
    [switch]$Analyze = $true,
    [switch]$Clean = $false,
    [switch]$Force = $false
)

$ROOT = "C:\Users\Usuario\Jarvis"
$ENGINE = "$ROOT\hybrid_engine"

Write-Host @"
╔══════════════════════════════════════════════════════════════╗
║              JARVIS CLEANUP UTILITY v1.0                     ║
║         Анализ и очистка проекта от ненужных файлов         ║
╚══════════════════════════════════════════════════════════════╝
"@ -ForegroundColor Cyan

# ============================================================
# 1. АНАЛИЗ РАЗМЕРОВ
# ============================================================
if ($Analyze) {
    Write-Host "`n📊 АНАЛИЗ РАЗМЕРОВ ПРОЕКТА:" -ForegroundColor Yellow
    
    # Размер всей папки Jarvis
    $totalSize = (Get-ChildItem -Path $ROOT -Recurse -File | Measure-Object -Property Length -Sum).Sum / 1GB
    Write-Host "   Общий размер проекта: $([math]::Round($totalSize, 2)) GB"
    
    # Размер target (скомпилированное)
    if (Test-Path "$ENGINE\target") {
        $targetSize = (Get-ChildItem -Path "$ENGINE\target" -Recurse -File | Measure-Object -Property Length -Sum).Sum / 1MB
        Write-Host "   → target/: $([math]::Round($targetSize, 2)) MB" -ForegroundColor Red
    }
    
    # Размер индексов
    $indexes = @("my_index", "test_index", "my_indexcargo", "test_save")
    foreach ($idx in $indexes) {
        $idxPath = "$ENGINE\$idx"
        if (Test-Path $idxPath) {
            $idxSize = (Get-ChildItem -Path $idxPath -Recurse -File | Measure-Object -Property Length -Sum).Sum / 1MB
            Write-Host "   → $idx/: $([math]::Round($idxSize, 2)) MB" -ForegroundColor Yellow
        }
    }
    
    # Бэкапы .bak
    $bakFiles = Get-ChildItem -Path $ENGINE -Recurse -Filter *.bak -File
    if ($bakFiles) {
        $bakSize = ($bakFiles | Measure-Object -Property Length -Sum).Sum / 1MB
        Write-Host "   → *.bak файлы: $($bakFiles.Count) шт, $([math]::Round($bakSize, 2)) MB" -ForegroundColor Yellow
    }
    
    # Старые JSON-векторографы
    $oldJsons = Get-ChildItem -Path $ROOT -Filter *.json | Where-Object { $_.Name -match '^\d+$|patch|commands|format' }
    if ($oldJsons) {
        $jsonSize = ($oldJsons | Measure-Object -Property Length -Sum).Sum / 1MB
        Write-Host "   → старые JSON: $($oldJsons.Count) шт, $([math]::Round($jsonSize, 2)) MB" -ForegroundColor Yellow
    }
    
    # Логи и временные файлы
    $logs = Get-ChildItem -Path $ROOT -Recurse -Include *.log, *.tmp, *.temp -File
    if ($logs) {
        $logsSize = ($logs | Measure-Object -Property Length -Sum).Sum / 1MB
        Write-Host "   → логи/*.tmp: $($logs.Count) шт, $([math]::Round($logsSize, 2)) MB" -ForegroundColor Yellow
    }
}

# ============================================================
# 2. ОПРЕДЕЛЕНИЕ НЕНУЖНЫХ ФАЙЛОВ
# ============================================================
$unnecessary = @()

# Файлы для удаления (если Clean включён)
if ($Clean) {
    Write-Host "`n🗑️ ПОИСК НЕНУЖНЫХ ФАЙЛОВ..." -ForegroundColor Yellow
    
    # Бэкапы .bak
    $unnecessary += Get-ChildItem -Path $ENGINE -Recurse -Filter *.bak -File
    
    # Старые индексы (кроме my_index, если он нужен)
    $unnecessary += Get-ChildItem -Path $ENGINE -Directory | Where-Object { 
        $_.Name -match '^test_index$|^my_indexcargo$|^test_save$' 
    }
    
    # Старые JSON в корне
    $unnecessary += Get-ChildItem -Path $ROOT -Filter *.json | Where-Object { 
        $_.Name -match '^\d+$|patch|commands|format' -and $_.Name -notlike '*final*' 
    }
    
    # Временные файлы Rust
    $unnecessary += Get-ChildItem -Path $ENGINE -Recurse -Include *.exp, *.lib, *.pdb, *.dll -File
    
    # Логи
    $unnecessary += Get-ChildItem -Path $ROOT -Recurse -Include *.log, *.tmp, *.temp -File
}

# ============================================================
# 3. ПРЕДВАРИТЕЛЬНЫЙ ПРОСМОТР
# ============================================================
if ($unnecessary) {
    Write-Host "`n📋 НАЙДЕНО $($unnecessary.Count) ОБЪЕКТОВ ДЛЯ УДАЛЕНИЯ:" -ForegroundColor Red
    $totalSize = 0
    foreach ($item in $unnecessary) {
        if ($item.PSIsContainer) {
            $size = (Get-ChildItem $item.FullName -Recurse -File | Measure-Object Length -Sum).Sum / 1MB
            Write-Host "   📁 $($item.FullName) ($([math]::Round($size, 2)) MB)" -ForegroundColor Gray
            $totalSize += $size
        } else {
            Write-Host "   📄 $($item.FullName) ($([math]::Round($item.Length/1MB, 2)) MB)" -ForegroundColor Gray
            $totalSize += $item.Length / 1MB
        }
    }
    Write-Host "   Всего: $([math]::Round($totalSize, 2)) MB" -ForegroundColor Red
    
    # ============================================================
    # 4. УДАЛЕНИЕ
    # ============================================================
    if ($Force -or $Clean) {
        $confirm = if ($Force) { "y" } else { Read-Host "`n⚠️ Удалить все эти файлы? (y/n)" }
        if ($confirm -eq 'y') {
            foreach ($item in $unnecessary) {
                try {
                    if ($item.PSIsContainer) {
                        Remove-Item -Path $item.FullName -Recurse -Force
                        Write-Host "   ✅ Удалена папка: $($item.FullName)" -ForegroundColor Green
                    } else {
                        Remove-Item -Path $item.FullName -Force
                        Write-Host "   ✅ Удалён файл: $($item.FullName)" -ForegroundColor Green
                    }
                } catch {
                    Write-Host "   ❌ Ошибка: $($item.FullName) - $_" -ForegroundColor Red
                }
            }
            Write-Host "`n🧹 ОЧИСТКА ЗАВЕРШЕНА!" -ForegroundColor Green
        } else {
            Write-Host "`n⏸️ Очистка отменена" -ForegroundColor Yellow
        }
    }
} else {
    Write-Host "`n✅ Ненужных файлов не найдено!" -ForegroundColor Green
}

# ============================================================
# 5. ИТОГОВЫЙ РАЗМЕР
# ============================================================
if ($Clean -and $confirm -eq 'y') {
    $newSize = (Get-ChildItem -Path $ROOT -Recurse -File | Measure-Object -Property Length -Sum).Sum / 1GB
    Write-Host "`n📊 Новый размер проекта: $([math]::Round($newSize, 2)) GB" -ForegroundColor Cyan
    Write-Host "   Сэкономлено: $([math]::Round($totalSize/1024, 2)) GB" -ForegroundColor Green
}

Write-Host @"

🏃 ДАЛЬНЕЙШИЕ ДЕЙСТВИЯ:
   1. Перейти в проект: cd $ENGINE
   2. Очистить кэш: cargo clean
   3. Пересобрать: cargo build --release
   4. Закоммитить: git add . && git commit -m "cleanup"
   5. Запушить: git push origin master
"@ -ForegroundColor Cyan