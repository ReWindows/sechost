#pragma once
#include "../windissect_forwards.h"

// Reconstructed from sechost.dll by Windissect. 14 member(s).
namespace IsolationApi {
class TelemetryHelper {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogAcProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z
    static void LogAcProcessCreationFailure(long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJ@Z
    static void LogAppContainerCreationFailure(long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogAttributeListGenerationError@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
    static void LogAttributeListGenerationError(long, unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogContainerNotFoundError@TelemetryHelper@IsolationApi@@SAXPEBG@Z
    static void LogContainerNotFoundError(unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateIsolatedProcessSuccess@TelemetryHelper@IsolationApi@@SAXXZ
    static void LogCreateIsolatedProcessSuccess();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ
    static void LogCreateIsolationContainerSuccess();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateNormalProcessError@TelemetryHelper@IsolationApi@@SAXJ@Z
    static void LogCreateNormalProcessError(long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogDeleteContainerError@TelemetryHelper@IsolationApi@@SAXJ@Z
    static void LogDeleteContainerError(long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogDeleteIsolationContainerSuccess@TelemetryHelper@IsolationApi@@SAXXZ
    static void LogDeleteIsolationContainerSuccess();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogIsolatedProcessTokenCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
    static void LogIsolatedProcessTokenCreationFailure(long, unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
    static void LogRacProcessCreationFailure(long, unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogRestrictedAppContainerCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
    static void LogRestrictedAppContainerCreationFailure(long, unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogUiRacProcessCreationFailure@TelemetryHelper@IsolationApi@@SAXJPEBG@Z
    static void LogUiRacProcessCreationFailure(long, unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogUnknownParsingError@TelemetryHelper@IsolationApi@@SAXJ@Z
    static void LogUnknownParsingError(long);
};
} // namespace IsolationApi
