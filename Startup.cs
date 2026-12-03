using System;
using System.Collections.Generic;
using System.Linq;

namespace corekeeperguide2026;

public static class BuildInfo
{
    public const string Version = "v9kt-0ac013";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
