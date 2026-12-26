#Requires -Version 7.2
$ErrorActionPreference = 'Stop'
$package = Join-Path $PSScriptRoot 'build/client.nupkg'
$dll = Join-Path $PSScriptRoot 'dist/ViGEmClient.dll'
$expected = '5115F9A8B913B110D531A494387C6C7ED908DAFFF75995F1ED33BD892602753F'
if ((Test-Path $dll) -and (Get-FileHash $dll).Hash -eq $expected) {return}
if (!(Test-Path $package)) {
    Invoke-WebRequest -Uri 'https://api.nuget.org/v3-flatcontainer/nefarius.vigem.client/1.21.256/nefarius.vigem.client.1.21.256.nupkg' -OutFile $package
}
if ((Get-FileHash $package).Hash -ne 'FF460031B33E0882CD1166FE2D072D0FE97578480C61ED85DCCFA6C930FDB55E') {
    throw 'Unexpected NuGet package checksum'
}
# Read the embedded x86 native library as data. No package code is run.
$zip = [IO.Compression.ZipFile]::OpenRead($package)
$stream = [IO.MemoryStream]::new()
try {
    $entry = $zip.GetEntry('lib/netstandard2.0/Nefarius.ViGEm.Client.dll').Open()
    try { $entry.CopyTo($stream) } finally { $entry.Dispose() }
} finally { $zip.Dispose() }
$stream.Position = 0
$pe = [System.Reflection.PortableExecutable.PEReader]::new($stream)
try {
    $md = [System.Reflection.Metadata.PEReaderExtensions]::GetMetadataReader($pe)
    $offset = $pe.PEHeaders.CorHeader.ResourcesDirectory.RelativeVirtualAddress
    foreach ($handle in $md.ManifestResources) {
        $resource = $md.GetManifestResource($handle)
        if ($md.GetString($resource.Name) -ne 'costura32.vigemclient.dll') {continue}
        $reader = $pe.GetSectionData($offset+[int]$resource.Offset).GetReader()
        $bytes = $reader.ReadBytes($reader.ReadInt32())
        if ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)) -ne $expected) {
            throw 'Unexpected DLL checksum'
        }
        [IO.File]::WriteAllBytes($dll, $bytes)
        return
    }
    throw 'Native x86 resource missing'
} finally { $pe.Dispose() }
