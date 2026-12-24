use crate::helpers::*;
use crate::ids::FLICKERING_SPIRIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Flickering Spirit: Flying
// {3}{W}: Exile this creature, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLICKERING_SPIRIT, "Flickering Spirit", "{3}{W}", &["Spirit"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}")],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("{3}{W}: Exile this creature, then return it to the battlefield under its owner's control."),
        )
}
