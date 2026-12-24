use crate::ids::SURGE_OF_SALVATION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Surge of Salvation: You and permanents you control gain hexproof until end of turn. Prevent all damage that black and/or red sources would deal to creatures you control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGE_OF_SALVATION, "Surge of Salvation", "{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2c: the permanents are fixed as this resolves.
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::permanent().you_control()),
                ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Hexproof))),
            ),
            // Rules 615.1a, 611.2c: both are rules changes for the rest of
            // the turn, covering creatures that arrive later too.
            Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::you_have(Ability::Keyword(Keyword::Hexproof))),
                Ability::Static(StaticAbility::Prevent {
                    combat: None,
                    to: Some(ObjectFilter::creature().you_control()),
                    to_player: None,
                    from: Some(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .color(Color::Black)
                            .color(Color::Red),
                    ),
                    amount: Default::default(),
                    then: None,
                }),
            ]),
        ]),
    )
}
