use crate::helpers::*;
use crate::ids::WINDS_OF_QAL_SISMA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Winds of Qal Sisma: Prevent all combat damage that would be dealt this turn.
// Ferocious — If you control a creature with power 4 or greater, instead prevent all combat damage that would be dealt this turn by creatures your opponents control.
pub fn card() -> CardDefinition {
    let prevent = |from: Option<ObjectFilter>| {
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from,
            amount: Default::default(),
            then: None,
        })])
    };
    CardDefinition::instant(WINDS_OF_QAL_SISMA, "Winds of Qal Sisma", "{1}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: covers creatures that arrive later too.
        Effect::if_else(
            ferocious(),
            prevent(Some(ObjectFilter::creature().opponent_controls())),
            prevent(None),
        ),
    )
}
