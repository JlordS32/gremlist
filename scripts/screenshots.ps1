$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$out = New-Item -ItemType Directory -Force "$root/shots"
$notes = New-Item -ItemType Directory -Force "$env:RUNNER_TEMP/gremlist-home"
Copy-Item "$PSScriptRoot/sample.json" "$notes/gremlist.json"
$env:GREMLIST_HOME = $notes.FullName

gh release download -R pal1000/mesa-dist-win -p "*-release-msvc.7z" -O mesa.7z
7z x mesa.7z -o"$env:RUNNER_TEMP/mesa" -y | Out-Null
$app = New-Item -ItemType Directory -Force "$env:RUNNER_TEMP/gremlist-app"
Copy-Item "$env:RUNNER_TEMP/mesa/x64/*.dll" $app
Copy-Item "$root/target/release/gremlist.exe" $app

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class Look {
    public delegate bool Each(IntPtr window, IntPtr extra);
    [StructLayout(LayoutKind.Sequential)] public struct Box { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool EnumWindows(Each each, IntPtr extra);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Box box);
    [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr window, int index);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr window, StringBuilder text, int size);
    public static void List(uint wanted) {
        EnumWindows((window, extra) => {
            uint process; GetWindowThreadProcessId(window, out process);
            if (process != wanted) return true;
            var text = new StringBuilder(200); GetWindowText(window, text, 200);
            Box box; GetWindowRect(window, out box);
            Console.WriteLine("{0,-24} visible={1,-5} topmost={2,-5} {3},{4} {5}x{6}", text, IsWindowVisible(window),
                (GetWindowLong(window, -20) & 8) != 0, box.Left, box.Top, box.Right - box.Left, box.Bottom - box.Top);
            return true;
        }, IntPtr.Zero);
    }
}
"@

$back = New-Object System.Windows.Forms.Form
$back.FormBorderStyle = "None"
$back.WindowState = "Maximized"
$back.BackColor = [System.Drawing.Color]::FromArgb(70, 110, 150)
$back.Show()
[System.Windows.Forms.Application]::DoEvents()

$running = Start-Process "$app/gremlist.exe" -PassThru
function Shoot($name) {
    [System.Windows.Forms.Application]::DoEvents()
    $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $picture = New-Object System.Drawing.Bitmap $screen.Width, $screen.Height
    [System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($screen.Location, [System.Drawing.Point]::Empty, $screen.Size)
    $picture.Save("$out/$name.png")
}
Start-Sleep 12
Shoot "start"
[Look]::List($running.Id)
if ($running.HasExited) { throw "Gremlist stopped with $($running.ExitCode)" }
$before = $running.TotalProcessorTime
Start-Sleep 10
$running.Refresh()
"Processor time in 10 seconds: $(($running.TotalProcessorTime - $before).TotalSeconds) s, memory: $([int]($running.WorkingSet64 / 1MB)) MB"
Start-Process "$app/gremlist.exe" -Wait
Shoot "later"
if ($running.HasExited) { throw "Gremlist stopped with $($running.ExitCode)" }
Stop-Process $running
