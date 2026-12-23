#ifndef QUEUE_BRIDGE_H
#define QUEUE_BRIDGE_H

#include <stdint.h>

enum { QUEUE_SCENARIO_COUNT = 3, QUEUE_SLOT_COUNT = 8 };
enum {
    QUEUE_SUCCESS = 0,
    QUEUE_INVALID_RATE = 1,
    QUEUE_INVALID_COUNTERS = 2,
    QUEUE_ENGINE_ERROR = 3,
    QUEUE_INVALID_REPLICATIONS = 4,
};

typedef struct {
    double peak_rate;
    double minimum_rate;
    double maximum_rate;
    uint32_t regular_counters;
    uint32_t minimum_counters;
    uint32_t maximum_counters;
    uint32_t replications;
    uint32_t minimum_replications;
    uint32_t maximum_replications;
} QueueDefaults;

typedef struct {
    double mean_wait_minutes;
    double over_target_pct;
    double slot_queues[QUEUE_SLOT_COUNT];
} QueueScenario;

typedef struct {
    uint64_t seed;
    double target_wait_minutes;
    uint32_t replications;
    uint32_t demand_slot_index;
    uint32_t extra_counter_slot_index;
    uint32_t slot_start_minutes[QUEUE_SLOT_COUNT];
    QueueScenario scenarios[QUEUE_SCENARIO_COUNT];
} QueueResults;

// The caller owns the output storage. Only QUEUE_SUCCESS initializes it.
int32_t queue_demo_defaults(QueueDefaults *out);
int32_t queue_demo_run(double rate, uint32_t counters, uint32_t replications, QueueResults *out);

static inline QueueScenario queue_scenario_at(const QueueResults *result, uint32_t index) {
    return result->scenarios[index];
}

static inline uint32_t queue_slot_start_at(const QueueResults *result, uint32_t index) {
    return result->slot_start_minutes[index];
}

static inline double queue_slot_value_at(const QueueScenario *scenario, uint32_t index) {
    return scenario->slot_queues[index];
}

#endif
