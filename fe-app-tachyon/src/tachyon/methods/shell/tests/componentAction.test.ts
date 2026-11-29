import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => ({
  executeShellCommand: vi.fn(),
  fsRead: vi.fn(),
}));

vi.mock('../../../../helpers', () => ({
  executeShellCommand: mocks.executeShellCommand,
}));

import { TachyonShellMethods } from '../index';

describe('TachyonShellMethods.componentAction', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    mocks.executeShellCommand.mockReset();
    mocks.fsRead.mockReset();
    vi.stubGlobal('fs', {
      read: mocks.fsRead,
    });
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it('reads only compatible TorrServer release metadata using the fixed catalogue action', async () => {
    const entry = {
      tag: 'Silo.3',
      compatible_asset: {
        architecture: 'arm64',
        size: 4096,
        sha256: 'a'.repeat(64),
        name: 'TorrServer-linux-arm64',
        url: 'https://github.com/YouROK/TorrServer/releases/download/Silo.3/TorrServer-linux-arm64',
      },
      installable: false,
      check_mode: 'manual',
    };
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: JSON.stringify([entry]),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.torrServerCatalog()).resolves.toEqual({
      success: true,
      data: [entry],
    });
    expect(mocks.executeShellCommand).toHaveBeenCalledTimes(1);
    expect(mocks.executeShellCommand).toHaveBeenCalledWith({
      command: '/usr/bin/tachyon',
      args: ['component_list_releases', 'torrserver', '5'],
      timeout: 25000,
    });
    for (const invalid of [
      [{ ...entry, installable: true }],
      [
        {
          ...entry,
          compatible_asset: { ...entry.compatible_asset, sha256: '' },
        },
      ],
      [
        {
          ...entry,
          compatible_asset: {
            ...entry.compatible_asset,
            url: 'https://example.com',
          },
        },
      ],
      [entry, entry],
      [null],
    ]) {
      mocks.executeShellCommand.mockResolvedValueOnce({
        stdout: JSON.stringify(invalid),
        stderr: '',
        code: 0,
      });
      await expect(TachyonShellMethods.torrServerCatalog()).resolves.toEqual({
        success: false,
      });
    }
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: '[]',
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.torrServerCatalog()).resolves.toEqual({
      success: true,
      data: [],
    });
  });

  it('reads the firmware catalogue without any firmware mutation command', async () => {
    const entry = {
      tag: 'r38616-8bd00e04f3',
      installed_revision: 'r38526-1234567',
      update_available: true,
      catalog_scope: 'current_snapshot',
      experimental: true,
      check_mode: 'manual',
      installable: false,
      install_block_reason: 'native_upgrade_not_qualified',
    };
    mocks.executeShellCommand.mockResolvedValue({
      stdout: JSON.stringify([entry]),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.openWrtFirmwareCatalog()).resolves.toEqual(
      { success: true, data: entry },
    );
    expect(mocks.executeShellCommand).toHaveBeenCalledTimes(1);
    expect(mocks.executeShellCommand).toHaveBeenCalledWith({
      command: '/usr/bin/tachyon',
      args: ['component_list_releases', 'openwrt', '1'],
      timeout: 25000,
    });
  });

  it('accepts stable series metadata without authorizing installation', async () => {
    const entry = {
      tag: 'r38616-8bd00e04f3',
      installed_revision: 'r38526-1234567',
      installed_version: '25.12.5',
      candidate_version: '25.12.6',
      update_available: true,
      catalog_scope: 'stable_series',
      memory_observation: {
        image_size_bytes: 4096,
        available_memory_bytes: 2048,
        image_exceeds_available_ram: true,
        tmpfs_available_bytes: 8192,
        image_exceeds_tmpfs_capacity: false,
        native_handoff_verified: false,
      },
      experimental: true,
      check_mode: 'manual',
      installable: false,
      install_block_reason: 'native_upgrade_not_qualified',
    };
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: JSON.stringify([entry]),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.openWrtFirmwareCatalog()).resolves.toEqual(
      { success: true, data: entry },
    );
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: JSON.stringify([
        {
          ...entry,
          memory_observation: {
            ...entry.memory_observation,
            native_handoff_verified: true,
          },
        },
      ]),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.openWrtFirmwareCatalog()).resolves.toEqual(
      { success: false, reason: 'catalog_unavailable' },
    );
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: JSON.stringify([
        {
          ...entry,
          memory_observation: {
            ...entry.memory_observation,
            image_exceeds_tmpfs_capacity: true,
          },
        },
      ]),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.openWrtFirmwareCatalog()).resolves.toEqual(
      { success: false, reason: 'catalog_unavailable' },
    );
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: JSON.stringify([{ ...entry, update_available: false }]),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.openWrtFirmwareCatalog()).resolves.toEqual(
      { success: false, reason: 'catalog_unavailable' },
    );
  });

  it('preserves catalogue failure reasons and rejects unsafe or legacy payloads', async () => {
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: JSON.stringify({ reason: 'no_compatible_image' }),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.openWrtFirmwareCatalog()).resolves.toEqual(
      { success: false, reason: 'no_compatible_image' },
    );
    mocks.executeShellCommand.mockResolvedValueOnce({
      stdout: JSON.stringify([{ tag: 'unknown', installable: true }]),
      stderr: '',
      code: 0,
    });
    await expect(TachyonShellMethods.openWrtFirmwareCatalog()).resolves.toEqual(
      { success: false, reason: 'catalog_unavailable' },
    );
  });

  it('does not fail Tachyon self-update when status polling disappears after package replacement', async () => {
    let showVersionCalls = 0;
    mocks.fsRead.mockRejectedValue(new Error('Access denied'));
    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: '',
          stderr: 'Unknown command',
          code: 1,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: showVersionCalls++ === 0 ? '0.7.17.10\n' : '0.7.17.11\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'install',
      '0.7.17.11',
    );

    await vi.advanceTimersByTimeAsync(45000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        component: 'tachyon',
        action: 'install',
        message: 'Tachyon has been installed',
        current_version: '0.7.17.11',
        latest_version: '0.7.17.11',
        changed: true,
        status: 'latest',
      },
    });
  });

  it('returns the backend component action start error message', async () => {
    mocks.executeShellCommand.mockResolvedValue({
      stdout: JSON.stringify({
        success: false,
        message: 'Another component action is already running',
      }),
      stderr: '',
      code: 1,
    });

    await expect(
      TachyonShellMethods.componentActionStart('tachyon-core', 'install'),
    ).resolves.toEqual({
      success: false,
      error: 'Another component action is already running',
    });
  });

  it('keeps following a component job after the former browser-side wait timeout while the backend reports it running', async () => {
    let stateReads = 0;

    mocks.fsRead.mockImplementation(() =>
      Promise.resolve(
        JSON.stringify(
          stateReads++ < 401
            ? {
                success: true,
                running: true,
                component: 'tachyon-core',
                action: 'check_update',
                message: 'Component action is running',
                job_id: 'job-1',
              }
            : {
                success: true,
                running: false,
                component: 'tachyon-core',
                action: 'check_update',
                message: 'tachyon-core is up to date',
                current_version: '0.3.10',
                latest_version: '0.3.10',
                changed: false,
                status: 'latest',
              },
        ),
      ),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: JSON.stringify({
            success: true,
            running: true,
            component: 'tachyon-core',
            action: 'check_update',
            message: 'Component action is running',
            job_id: 'job-1',
          }),
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon-core',
      'check_update',
    );

    await vi.advanceTimersByTimeAsync(10 * 60 * 1000 + 3000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        running: false,
        component: 'tachyon-core',
        action: 'check_update',
        message: 'tachyon-core is up to date',
        current_version: '0.3.10',
        latest_version: '0.3.10',
        changed: false,
        status: 'latest',
      },
    });
  });

  it('keeps waiting when status polling briefly fails but UI state still reports the job running', async () => {
    mocks.fsRead
      .mockRejectedValueOnce(new Error('State is temporarily unavailable'))
      .mockResolvedValueOnce(
        JSON.stringify({
          success: true,
          running: false,
          component: 'tachyon-core',
          action: 'install',
          message: 'tachyon-core has been installed',
          current_version: '0.3.10',
          latest_version: '0.3.10',
          changed: true,
          status: 'latest',
        }),
      );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: '',
          stderr: 'Component action job was not found',
          code: 1,
        });
      }

      if (args[0] === 'get_ui_state') {
        return Promise.resolve({
          stdout: JSON.stringify({
            service: {
              tachyon: {
                running: 0,
                enabled: 1,
                status: 'stopped but enabled',
                dns_configured: 0,
              },
              tachyon_core: {
                running: 0,
                enabled: 1,
                status: 'stopped but enabled',
              },
            },
            capabilities: {
              tachyon_core_tailscale: 0,
              server_inbounds_enabled_count: 0,
            },
            actions: {
              service: [],
              latency: [],
              component: [
                {
                  success: true,
                  running: true,
                  component: 'tachyon-core',
                  action: 'install',
                  message: 'Component action is running',
                  job_id: 'job-1',
                },
              ],
              subscription: [],
            },
          }),
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon-core',
      'install',
    );

    await vi.advanceTimersByTimeAsync(3000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        running: false,
        component: 'tachyon-core',
        action: 'install',
        message: 'tachyon-core has been installed',
        current_version: '0.3.10',
        latest_version: '0.3.10',
        changed: true,
        status: 'latest',
      },
    });
    expect(mocks.executeShellCommand).toHaveBeenCalledWith({
      command: '/usr/bin/tachyon',
      args: ['get_ui_state'],
      timeout: 15000,
    });
  });

  it('keeps waiting through a transient RPC reply loss until the action state settles', async () => {
    mocks.fsRead
      .mockRejectedValueOnce(new Error('State is temporarily unavailable'))
      .mockResolvedValueOnce(
        JSON.stringify({
          success: true,
          running: false,
          component: 'tachyon-core',
          action: 'check_update',
          message: 'tachyon-core is up to date',
          current_version: '0.3.10',
          latest_version: '0.3.10',
          changed: false,
          status: 'latest',
        }),
      );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: '',
          stderr: 'No related RPC reply',
          code: 1,
        });
      }

      if (args[0] === 'get_ui_state') {
        return Promise.resolve({
          stdout: '',
          stderr: 'No related RPC reply',
          code: 1,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon-core',
      'check_update',
    );

    await vi.advanceTimersByTimeAsync(3000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        running: false,
        component: 'tachyon-core',
        action: 'check_update',
        message: 'tachyon-core is up to date',
        current_version: '0.3.10',
        latest_version: '0.3.10',
        changed: false,
        status: 'latest',
      },
    });
  });

  it('completes a Tachyon self-update when the backend is stuck reporting the job running (worker pid recycled, RPC eventually fails)', async () => {
    let rpcCalls = 0;

    mocks.fsRead.mockResolvedValue(
      JSON.stringify({
        success: true,
        running: true,
        component: 'tachyon',
        action: 'reinstall',
        message: 'Component action is running',
        job_id: 'job-1',
      }),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        rpcCalls++;
        if (rpcCalls <= 4) {
          return Promise.resolve({
            stdout: JSON.stringify({
              success: true,
              running: true,
              component: 'tachyon',
              action: 'reinstall',
              message: 'Component action is running',
              job_id: 'job-1',
            }),
            stderr: '',
            code: 0,
          });
        }
        return Promise.resolve({
          stdout: '',
          stderr: 'Connection refused',
          code: 1,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.2.78\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'reinstall',
      '1.2.78',
    );

    await vi.advanceTimersByTimeAsync(45000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        component: 'tachyon',
        action: 'reinstall',
        message: 'Tachyon has been installed',
        current_version: '1.2.78',
        latest_version: '1.2.78',
        changed: true,
        status: 'latest',
      },
    });
  });

  it('treats a stale job state as success for a Tachyon self-update when the installed version matches', async () => {
    let stateReads = 0;

    const stateFactory = () =>
      stateReads++ < 4
        ? {
            success: true,
            running: true,
            component: 'tachyon',
            action: 'reinstall',
            message: 'Component action is running',
            job_id: 'job-1',
          }
        : {
            success: false,
            running: false,
            component: 'tachyon',
            action: 'reinstall',
            message:
              'Component action job is stale or the worker process exited unexpectedly',
            job_id: 'job-1',
          };

    mocks.fsRead.mockImplementation(() =>
      Promise.resolve(JSON.stringify(stateFactory())),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: JSON.stringify(stateFactory()),
          stderr: '',
          code: 0,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.2.78\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'reinstall',
      '1.2.78',
    );

    await vi.advanceTimersByTimeAsync(10000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        component: 'tachyon',
        action: 'reinstall',
        message: 'Tachyon has been installed',
        current_version: '1.2.78',
        latest_version: '1.2.78',
        changed: true,
        status: 'latest',
      },
    });
  });

  it('keeps reporting the stale error when the installed version did not change', async () => {
    mocks.fsRead.mockResolvedValue(
      JSON.stringify({
        success: false,
        running: false,
        component: 'tachyon',
        action: 'reinstall',
        message:
          'Component action job is stale or the worker process exited unexpectedly',
        job_id: 'job-1',
      }),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: JSON.stringify({
            success: false,
            running: false,
            component: 'tachyon',
            action: 'reinstall',
            message:
              'Component action job is stale or the worker process exited unexpectedly',
            job_id: 'job-1',
          }),
          stderr: '',
          code: 0,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.2.77\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'reinstall',
      '1.2.78',
    );

    await vi.advanceTimersByTimeAsync(5000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: false,
        running: false,
        component: 'tachyon',
        action: 'reinstall',
        message:
          'Component action job is stale or the worker process exited unexpectedly',
        job_id: 'job-1',
      },
    });
  });

  it('completes a same-version Tachyon reinstall as success when the target version is unknown and the job is stale', async () => {
    mocks.fsRead.mockResolvedValue(
      JSON.stringify({
        success: false,
        running: false,
        component: 'tachyon',
        action: 'reinstall',
        message:
          'Component action job is stale or the worker process exited unexpectedly',
        job_id: 'job-1',
      }),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: '',
          stderr: 'Unknown command',
          code: 1,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.2.77\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'reinstall',
    );

    await vi.advanceTimersByTimeAsync(5000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        component: 'tachyon',
        action: 'reinstall',
        message: 'Tachyon has been installed',
        current_version: '1.2.77',
        latest_version: undefined,
        changed: true,
        status: 'latest',
      },
    });
  });

  it('completes a same-version Tachyon install as success when target version matches baseline and job is stale', async () => {
    mocks.fsRead.mockResolvedValue(
      JSON.stringify({
        success: false,
        running: false,
        component: 'tachyon',
        action: 'install',
        message:
          'Component action job is stale or the worker process exited unexpectedly',
        job_id: 'job-1',
      }),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: '',
          stderr: 'Unknown command',
          code: 1,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.2.77\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'install',
      '1.2.77',
    );

    await vi.advanceTimersByTimeAsync(5000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        component: 'tachyon',
        action: 'install',
        message: 'Tachyon has been installed',
        current_version: '1.2.77',
        latest_version: '1.2.77',
        changed: true,
        status: 'latest',
      },
    });
  });

  it('closes the modal with success when a self-update never confirms and the hard timeout is reached', async () => {
    mocks.fsRead.mockRejectedValue(new Error('Access denied'));
    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: '',
          stderr: 'Unknown command',
          code: 1,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.2.77\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'install',
    );

    await vi.advanceTimersByTimeAsync(121000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        component: 'tachyon',
        action: 'install',
        message: 'Tachyon has been installed',
        current_version: '1.2.77',
        latest_version: undefined,
        changed: true,
        status: 'latest',
      },
    });
  });

  it('fails a self-update on the hard timeout when the target version is known but never reached', async () => {
    mocks.fsRead.mockResolvedValue(
      JSON.stringify({
        success: true,
        running: true,
        component: 'tachyon',
        action: 'reinstall',
        message: 'Component action is running',
        job_id: 'job-1',
      }),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: JSON.stringify({
            success: true,
            running: true,
            component: 'tachyon',
            action: 'reinstall',
            message: 'Component action is running',
            job_id: 'job-1',
          }),
          stderr: '',
          code: 0,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.2.77\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'reinstall',
      '1.2.78',
    );

    await vi.advanceTimersByTimeAsync(121000);

    await expect(responsePromise).resolves.toEqual({
      success: false,
      error: 'Tachyon update did not complete within the timeout',
    });
  });

  it('does not prematurely confirm same-release Tachyon update while the background job is still running', async () => {
    let jobFinished = false;

    mocks.fsRead.mockImplementation(() =>
      Promise.resolve(
        JSON.stringify({
          success: true,
          running: !jobFinished,
          component: 'tachyon',
          action: 'install',
          message: jobFinished
            ? 'Tachyon has been installed'
            : 'Component action is running',
          current_version: '1.3.4',
          latest_version: '1.3.4',
          job_id: 'job-1',
        }),
      ),
    );

    mocks.executeShellCommand.mockImplementation(({ args }) => {
      if (args[0] === 'component_action_status') {
        return Promise.resolve({
          stdout: JSON.stringify({
            success: true,
            running: !jobFinished,
            component: 'tachyon',
            action: 'install',
            message: jobFinished
              ? 'Tachyon has been installed'
              : 'Component action is running',
            current_version: '1.3.4',
            latest_version: '1.3.4',
            job_id: 'job-1',
          }),
          stderr: '',
          code: 0,
        });
      }

      if (args[0] === 'show_version') {
        return Promise.resolve({
          stdout: '1.3.4\n',
          stderr: '',
          code: 0,
        });
      }

      return Promise.resolve({
        stdout: '',
        stderr: 'Unexpected command',
        code: 1,
      });
    });

    const responsePromise = TachyonShellMethods.waitComponentActionJob(
      'job-1',
      'tachyon',
      'install',
      '1.3.4',
    );

    // After 5 seconds, job is still running: must not resolve yet
    await vi.advanceTimersByTimeAsync(5000);
    let resolved = false;
    responsePromise.then(() => {
      resolved = true;
    });
    await Promise.resolve();
    expect(resolved).toBe(false);

    // Now job finishes in backend
    jobFinished = true;
    await vi.advanceTimersByTimeAsync(3000);

    await expect(responsePromise).resolves.toEqual({
      success: true,
      data: {
        success: true,
        running: false,
        component: 'tachyon',
        action: 'install',
        message: 'Tachyon has been installed',
        current_version: '1.3.4',
        latest_version: '1.3.4',
        job_id: 'job-1',
      },
    });
  });
});
