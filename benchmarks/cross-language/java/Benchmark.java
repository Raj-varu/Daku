import java.util.ArrayList;

public final class Benchmark {
  static long transform(long x) { return x * 3 + 1; }

  public static void main(String[] args) {
    String workload = args.length == 0 ? "" : args[0];
    long checksum = 0;
    switch (workload) {
      case "numeric": for (long i = 0; i < 50_000_000L; i++) checksum += i; break;
      case "calls": for (long i = 0; i < 10_000_000L; i++) checksum += transform(i); break;
      case "array": {
        ArrayList<Long> values = new ArrayList<>(1_000_000);
        for (long i = 0; i < 1_000_000L; i++) values.add(i);
        for (long value : values) checksum += value;
        break;
      }
      case "object": {
        class Item { long x; final long y = 7; }
        Item item = new Item();
        for (long i = 0; i < 5_000_000L; i++) { item.x = i; checksum += item.x + item.y; }
        break;
      }
      case "hof": {
        ArrayList<Long> values = new ArrayList<>();
        for (long i = 0; i < 500_000L; i++) values.add(i);
        ArrayList<Long> mapped = new ArrayList<>(values.size());
        for (long value : values) mapped.add(value * 2);
        ArrayList<Long> filtered = new ArrayList<>();
        for (long value : mapped) if (value > 500_000L) filtered.add(value);
        for (long value : filtered) checksum += value;
        break;
      }
      case "startup": System.out.println("READY"); return;
      default: throw new IllegalArgumentException("unknown workload");
    }
    System.out.println("RESULT|" + workload + "|" + checksum);
  }
}
