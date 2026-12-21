$ErrorActionPreference = 'Stop'

# Download only as data: no code from the source repository is executed.
$revision = '6c065549ffc925799e85d7cf6dfb4c375d297c24'
$frameBytes = 3492 # 36 rows of 96 ASCII characters followed by LF.
$frameCount = 6572
$destination = Join-Path $PSScriptRoot 'frames.txt'
$temporaryArchive = [System.IO.Path]::GetTempFileName()
$temporaryFrames = Join-Path $PSScriptRoot 'frames.download'

try {
    Invoke-WebRequest -Uri "https://codeload.github.com/trung-kieen/bad-apple-ascii/zip/$revision" -OutFile $temporaryArchive
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [System.IO.Compression.ZipFile]::OpenRead($temporaryArchive)
    try {
        $entries = @($archive.Entries | Where-Object {
            $_.FullName -match '/frames-ascii/out\d{4}\.jpg\.txt$'
        } | Sort-Object FullName)
        if ($entries.Count -ne $frameCount) { throw 'Unexpected frame count' }

        $output = [System.IO.File]::Create($temporaryFrames)
        try {
            for ($index = 0; $index -lt $entries.Count; $index++) {
                $entry = $entries[$index]
                $expectedName = 'out{0:D4}.jpg.txt' -f ($index + 1)
                if ($entry.Name -ne $expectedName -or $entry.Length -ne $frameBytes) {
                    throw "Unexpected frame format: $($entry.FullName)"
                }
                $inputFrame = $entry.Open()
                try { $inputFrame.CopyTo($output) } finally { $inputFrame.Dispose() }
            }
        } finally { $output.Dispose() }
    } finally { $archive.Dispose() }

    Move-Item -LiteralPath $temporaryFrames -Destination $destination -Force
    Write-Output "Saved $frameCount frames to $destination"
} finally {
    Remove-Item -LiteralPath $temporaryArchive -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $temporaryFrames -Force -ErrorAction SilentlyContinue
}
