use crate::helpers::*;
use crate::ids::MISTER_IMMORTAL;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mister Immortal: {2}{G}: Return this card from your graveyard or from exile to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTER_IMMORTAL,
        "Mister Immortal",
        "{1}{G}",
        &["Mutant", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 113.6m: it works only in the zones it returns him from.
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{2}{G}")],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .in_exile()
        })
        .with_text(
            "{2}{G}: Return this card from your graveyard or from exile to the battlefield tapped.",
        ),
    )
}
