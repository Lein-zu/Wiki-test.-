// LF06-013. Load the identical packaged probe with a disposable page and IPC.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const src = fs.readFileSync(__dirname + '/../src-tauri/src/close_probe.js', 'utf8');
(async () => {
    for (const status of [null, undefined, 'true', 'false']) {
        for (const reply of ['failed', 'late', 'current']) {
            const app = status === null ? null : {dataset:{closePending:status},inert:false};
            let calls = 0, observed;
            const probe = vm.runInNewContext('(' + src + ')', {
                document:{getElementById:()=>app},
                window:{__TAURI__:{core:{invoke:async (command, args)=>{
                    calls++;
                    observed = [command, args.ticket, args.pending, app?.inert];
                    if (reply === 'failed') throw Error('offline');
                    return !args.pending && reply === 'current';
                }}}}
            });
            await probe(17);
            assert.equal(calls, 1);
            assert.deepEqual(observed, ['confirm_close', 17, status !== 'false',
                app ? status === 'false' : undefined]);
            if (app) assert.equal(app.inert, status === 'false' && reply === 'current');
        }
    }
    console.log('LF06-013 passed 12 page and IPC cases');
})().catch(e=>{console.error(e);process.exitCode=1;});
