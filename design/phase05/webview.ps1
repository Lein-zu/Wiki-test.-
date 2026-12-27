# Isolated Windows WebView2 control, including actual CapturePreview output.
$ErrorActionPreference = 'Stop'
$version = "1.0.2903.40"
nuget install Microsoft.Web.WebView2 -Version $version -OutputDirectory "$env:RUNNER_TEMP\packages" -NonInteractive -Source https://api.nuget.org/v3/index.json
if ($LASTEXITCODE) { throw "WebView2 SDK restore failed" }
$pkg = "$env:RUNNER_TEMP\packages\Microsoft.Web.WebView2.$version"
$env:PATH = "$pkg\runtimes\win-x64\native;$env:PATH"
$core = "$pkg\lib\net462\Microsoft.Web.WebView2.Core.dll"
$forms = "$pkg\lib\net462\Microsoft.Web.WebView2.WinForms.dll"
Add-Type -Path $core
Add-Type -Path $forms
Add-Type -ReferencedAssemblies $core,$forms,'System.Drawing','System.Windows.Forms','System' -TypeDefinition @'
using System;
using System.IO;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Web.WebView2.WinForms;
using Microsoft.Web.WebView2.Core;
public class OpticalProbe {
  public static void Run(string directory, string userData) {
    Exception failure = null;
    using (var host = new Form())
    using (var view = new WebView2()) {
      host.ClientSize = new System.Drawing.Size(520,184);
      view.Dock = DockStyle.Fill;
      host.Controls.Add(view);
      host.Shown += async (sender,e) => {
        try {
          var env = await CoreWebView2Environment.CreateAsync(null, userData);
          await view.EnsureCoreWebView2Async(env);
          var w = view.CoreWebView2;
          var ready = new TaskCompletionSource<bool>();
          w.NavigationCompleted += (s,a) => ready.TrySetResult(a.IsSuccess);
          w.Navigate("http://127.0.0.1:8921/design/phase05/probe.html");
          if (!await ready.Task) throw new Exception("Navigation failed");
          await Task.Delay(1200);
          var info = env.BrowserVersionString + " " + await w.ExecuteScriptAsync(
            "[navigator.userAgent,devicePixelRatio,innerWidth,innerHeight,getComputedStyle(document.getElementById('test')).backdropFilter]");
          File.WriteAllText(Path.Combine(directory,"runtime.txt"),info);
          using (var file = File.Create(Path.Combine(directory,"webview2.png"))) {
            await w.CapturePreviewAsync(CoreWebView2CapturePreviewImageFormat.Png,file);
          }
          var cleaned = await w.ExecuteScriptAsync(
            "document.getElementById('test').click();document.querySelectorAll('filter,[data-lens]').length");
          if (cleaned != "0") throw new Exception("Leaked glass");
        } catch (Exception ex) { failure = ex; }
        finally { host.Close(); }
      };
      Application.Run(host);
    }
    if (failure != null) throw failure;
  }
}
'@
[OpticalProbe]::Run((Resolve-Path evidence).Path,"$env:RUNNER_TEMP\webview-probe")
Get-Content evidence/runtime.txt
