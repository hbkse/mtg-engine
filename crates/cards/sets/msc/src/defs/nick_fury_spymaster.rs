use crate::helpers::*;
use crate::ids::NICK_FURY_SPYMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nick Fury, Spymaster: First strike
// Whenever a creature you control attacks alone, draw a card. Then you may put a creature card with mana value 3 or less from your hand onto the battlefield. It enters tapped and attacking and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NICK_FURY_SPYMASTER,
        "Nick Fury, Spymaster",
        "{4}{W}",
        &["Human", "Spy", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        // Rule 506.5.
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // "You may": choosing none puts nothing onto the battlefield.
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Creature)
                        .max_mana_value(3),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("entered"),
                // Rule 508.4: it enters attacking; it was never declared as an attacker.
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
                Effect::gain_keyword(Objects::named("entered"), Keyword::Indestructible),
            ]),
        )
        .with_text("Whenever a creature you control attacks alone, draw a card. Then you may put a creature card with mana value 3 or less from your hand onto the battlefield. It enters tapped and attacking and gains indestructible until end of turn."),
    )
}
