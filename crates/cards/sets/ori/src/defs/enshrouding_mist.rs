use crate::ids::ENSHROUDING_MIST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Enshrouding Mist: Target creature gets +1/+1 until end of turn. Prevent all damage that would be dealt to it this turn. If it's renowned, untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENSHROUDING_MIST, "Enshrouding Mist", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            // Rule 615.1a: a prevention effect on it for the turn.
            Effect::gain_ability(
                Objects::Target(0),
                Ability::Static(StaticAbility::Prevent {
                    then: None,
                    combat: None,
                    to: Some(ObjectFilter::attached_self()),
                    from: None,
                    to_player: None,
                    amount: Default::default(),
                }),
            ),
            Effect::If {
                condition: Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().renowned(true),
                },
                then: Box::new(Effect::Untap(Objects::Target(0))),
                otherwise: None,
            },
        ]),
    )
}
