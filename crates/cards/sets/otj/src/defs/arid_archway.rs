use crate::helpers::*;
use crate::ids::ARID_ARCHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Arid Archway: This land enters tapped.
// When this land enters, return a land you control to its owner's hand. If another Desert was returned this way, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARID_ARCHWAY, "Arid Archway")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                    1,
                ).named("chosen"),
                // "Another Desert", judged before it moves.
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .subtype("Desert")
                            .other(),
                    },
                    Effect::seq(vec![
                        Effect::ReturnToHand(Objects::named("chosen")),
                        Effect::surveil(1),
                    ]),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ),
            ]))
            .with_text("When this land enters, return a land you control to its owner's hand. If another Desert was returned this way, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
        )
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
            Colorless, Colorless,
        ]))))
}
