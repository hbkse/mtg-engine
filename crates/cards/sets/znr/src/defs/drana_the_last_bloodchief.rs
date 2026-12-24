use crate::helpers::*;
use crate::ids::DRANA_THE_LAST_BLOODCHIEF;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Drana, the Last Bloodchief: Flying
// Whenever Drana attacks, defending player chooses a nonlegendary creature card in your graveyard. You return that card to the battlefield with an additional +1/+1 counter on it. The creature is a Vampire in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANA_THE_LAST_BLOODCHIEF,
        "Drana, the Last Bloodchief",
        "{3}{B}{B}",
        &["Vampire", "Cleric"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::DefendingPlayer,
                    creature_card_in_your_graveyard().not_supertype(Supertype::Legendary),
                    1,
                )
                .named("chosen"),
                // Rule 611.2e: it's a Vampire as it enters.
                Effect::EntersWith {
                    what: Objects::named("chosen"),
                    changes: CharacteristicChanges {
                        add_subtypes: strings(&["Vampire"]),
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("Whenever Drana attacks, defending player chooses a nonlegendary creature card in your graveyard. You return that card to the battlefield with an additional +1/+1 counter on it. The creature is a Vampire in addition to its other types."),
    )
}
