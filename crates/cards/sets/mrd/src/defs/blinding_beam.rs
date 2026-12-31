use crate::ids::BLINDING_BEAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ForAsLongAs;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Blinding Beam: Choose one —
// • Tap two target creatures.
// • Creatures don't untap during target player's next untap step.
// Entwine {1} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLINDING_BEAM, "Blinding Beam", "{2}{W}")
        .with_ability(Ability::entwine("{1}"))
        .modal(vec![
            (
                vec![
                    TargetSpec::creature(),
                    TargetSpec::creature().different_from_target(0),
                ],
                Effect::Tap(Objects::EachTarget),
            ),
            // Rule 611.2c: creatures that arrive later are held too, and
            // only in that player's untap step, whoever's step comes first.
            (
                vec![TargetSpec::player()],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Target(0))),
                    effect: Box::new(Effect::player_gets(
                        PlayerRef::Target(0),
                        StaticAbility::Conditional {
                            condition: Condition::YourTurn,
                            ability: Box::new(StaticAbility::Restriction {
                                filter: ObjectFilter::creature(),
                                restriction: Restriction::DoesntUntap,
                            }),
                        },
                    )),
                },
            ),
        ])
}
