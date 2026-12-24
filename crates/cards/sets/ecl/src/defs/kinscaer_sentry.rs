use crate::helpers::*;
use crate::ids::KINSCAER_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kinscaer Sentry: First strike, lifelink
// Whenever this creature attacks, you may put a creature card with mana value X or less from your hand onto the battlefield tapped and attacking, where X is the number of attacking creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSCAER_SENTRY,
        "Kinscaer Sentry",
        "{1}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            // "You may": choosing none puts nothing onto the battlefield.
            Effect::ChooseObjects { add_to_chosen: false,
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(count(creatures_you_control().attacking())),
                count: mtg_engine_core::effect::Amount::Fixed(1),
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            }.named("entered"),
            // Rule 508.4: it enters attacking; it was never declared as an
            // attacker.
            Effect::PutIntoCombatAttacking(Objects::named("entered")),
        ]))
        .with_text("Whenever this creature attacks, you may put a creature card with mana value X or less from your hand onto the battlefield tapped and attacking, where X is the number of attacking creatures you control."),
    )
}
