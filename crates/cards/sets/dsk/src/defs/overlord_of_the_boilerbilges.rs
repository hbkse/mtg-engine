use crate::ids::OVERLORD_OF_THE_BOILERBILGES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Overlord of the Boilerbilges: Impending 4—{2}{R}{R} (If you cast this spell for its impending cost, it enters with four time counters and isn't a creature until the last is removed. At the beginning of your end step, remove a time counter from it.)
// Whenever this permanent enters or attacks, it deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERLORD_OF_THE_BOILERBILGES,
        "Overlord of the Boilerbilges",
        "{4}{R}{R}",
        &["Avatar", "Horror"],
        5,
        5,
    )
    .also_type(CardType::Enchantment)
    .impending(4, "{2}{R}{R}")
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("Whenever this permanent enters or attacks, it deals 4 damage to any target."),
    )
}
