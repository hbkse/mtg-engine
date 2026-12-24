use crate::helpers::creature_card_in_your_graveyard;
use crate::ids::IT_DOESNT_ADD_UP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// It Doesn't Add Up: Return target creature card from your graveyard to the battlefield. Suspect it. (It has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(IT_DOESNT_ADD_UP, "It Doesn't Add Up", "{3}{B}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            }
            .named("entered"),
            Effect::suspect(Objects::named("entered")),
        ]),
    )
}
