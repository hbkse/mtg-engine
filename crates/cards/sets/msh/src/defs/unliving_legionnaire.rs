use crate::helpers::*;
use crate::ids::UNLIVING_LEGIONNAIRE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unliving Legionnaire: Flying
// Power-up — {5}{B}{B}: Return up to one target creature card from your graveyard to your hand. Put two +1/+1 counters on this creature. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNLIVING_LEGIONNAIRE,
        "Unliving Legionnaire",
        "{3}{B}",
        &["Vampire", "Villain"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(cost("{5}{B}{B}"))],
            vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::plus_one_counters_on_self(2),
            ]),
        )
        .with_text("Power-up — {5}{B}{B}: Return up to one target creature card from your graveyard to your hand. Put two +1/+1 counters on this creature."),
    )
}
