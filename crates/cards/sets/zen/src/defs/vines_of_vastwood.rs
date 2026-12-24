use crate::ids::VINES_OF_VASTWOOD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Vines of Vastwood: Kicker {G} (You may pay an additional {G} as you cast this spell.)
// Target creature can't be the target of spells or abilities your opponents control this turn. If this spell was kicked, that creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VINES_OF_VASTWOOD, "Vines of Vastwood", "{G}")
        .with_ability(Ability::kicker("{G}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                // Rules 115.1 / 611.2c: the caster's opponents can't target
                // the creature chosen (fixed as this resolves) this turn.
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::CantBeTargeted {
                        filter: ObjectFilter::creature().with(Predicate::IsTarget(0)),
                        spells: Some(ObjectFilter::spell().opponent_controls()),
                        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
                    },
                )]),
                Effect::when(
                    Condition::Kicked,
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Fixed(4),
                        toughness: Amount::Fixed(4),
                    },
                ),
            ]),
        )
}
