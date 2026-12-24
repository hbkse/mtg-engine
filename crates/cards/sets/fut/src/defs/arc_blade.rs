use crate::ids::ARC_BLADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arc Blade: Arc Blade deals 2 damage to any target. Exile Arc Blade with three time counters on it.
// Suspend 3—{2}{R} (Rather than cast this card from your hand, you may pay {2}{R} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARC_BLADE, "Arc Blade", "{3}{R}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(2, 0),
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{2}{R}")
}
