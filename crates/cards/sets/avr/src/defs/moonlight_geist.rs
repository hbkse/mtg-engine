use crate::helpers::*;
use crate::ids::MOONLIGHT_GEIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Moonlight Geist: Flying
// {3}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.
pub fn card() -> CardDefinition {
    let prevent = |to: Option<ObjectFilter>, from: Option<ObjectFilter>| {
        Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(true),
            to,
            from,
            to_player: None,
            amount: Default::default(),
        })
    };
    CardDefinition::creature(MOONLIGHT_GEIST, "Moonlight Geist", "{2}{W}", &["Spirit"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}")],
                vec![],
                Effect::seq(vec![
                    Effect::gain_ability(
                        Objects::This,
                        prevent(Some(ObjectFilter::attached_self()), None),
                    ),
                    Effect::gain_ability(
                        Objects::This,
                        prevent(None, Some(ObjectFilter::attached_self())),
                    ),
                ]),
            )
            .with_text("{3}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn."),
        )
}
