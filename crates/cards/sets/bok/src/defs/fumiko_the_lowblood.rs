use crate::helpers::*;
use crate::ids::FUMIKO_THE_LOWBLOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Fumiko the Lowblood: Fumiko has bushido X, where X is the number of attacking creatures. (Whenever this creature blocks or becomes blocked, it gets +X/+X until end of turn.)
// Creatures your opponents control attack each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FUMIKO_THE_LOWBLOOD, "Fumiko the Lowblood", "{2}{R}{R}", &["Human", "Samurai"], 3,
2).legendary()
    // Rule 508.1k: every attacking creature, whoever controls it.
    .with_ability(Ability::bushido_x(count(ObjectFilter::creature().attacking())).with_text("Fumiko has bushido X, where X is the number of attacking creatures. (Whenever this creature blocks or becomes blocked, it gets +X/+X until end of turn.)")).with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().opponent_controls(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
