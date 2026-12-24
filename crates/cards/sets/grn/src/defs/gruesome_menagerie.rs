use crate::helpers::*;
use crate::ids::GRUESOME_MENAGERIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Gruesome Menagerie: Choose a creature card with mana value 1 in your graveyard, then do the same for creature cards with mana value 2 and 3. Return those cards to the battlefield.
pub fn card() -> CardDefinition {
    let choose = |mv: u32| Effect::ChooseObjects {
        chooser: PlayerRef::Controller,
        filter: creature_card_in_your_graveyard().mana_value(mv),
        count: Amount::Fixed(1),
        add_to_chosen: false,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    CardDefinition::sorcery(GRUESOME_MENAGERIE, "Gruesome Menagerie", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Not targets; each is chosen as it resolves, and a missing mana
            // value is skipped. All return at the same time (ruling).
            choose(1).named("chosen"),
            choose(2).joining("chosen"),
            choose(3).joining("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
