use crate::ids::MASCOT_INTERCEPTION;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Mascot Interception: This spell costs {3} less to cast if it targets a creature token.
// Gain control of target creature until end of turn. Untap that creature. It gets +2/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASCOT_INTERCEPTION, "Mascot Interception", "{3}{R}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).token(true),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
}
