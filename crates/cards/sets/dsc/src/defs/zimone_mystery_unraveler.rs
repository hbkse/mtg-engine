use crate::helpers::*;
use crate::ids::ZIMONE_MYSTERY_UNRAVELER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Zimone, Mystery Unraveler: Landfall — Whenever a land you control enters, manifest dread if this is the first time this ability has resolved this turn. Otherwise, you may turn a permanent you control face up. (To manifest dread, look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZIMONE_MYSTERY_UNRAVELER,
        "Zimone, Mystery Unraveler",
        "{2}{G}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::if_else(
                Condition::AmountEquals {
                    amount: Amount::ThisAbilityResolutionsThisTurn,
                    n: 1,
                },
                Effect::manifest_dread(),
                Effect::seq(vec![
                    // Rule 708.8: turned face up by an effect, with no cost.
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().you_control().face_down(true),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::TurnFaceUp(Objects::named("chosen")),
                ]),
            ),
        )
        .with_text("Landfall — Whenever a land you control enters, manifest dread if this is the first time this ability has resolved this turn. Otherwise, you may turn a permanent you control face up."),
    )
}
