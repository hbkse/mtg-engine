use crate::ids::IMAGINARY_THREATS;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Imaginary Threats: Creatures target opponent controls attack this turn if able. During that player's next untap step, creatures they control don't untap.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMAGINARY_THREATS, "Imaginary Threats", "{2}{U}{U}")
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::Restriction {
                        filter: ObjectFilter::creature().you_control(),
                        restriction: Restriction::attacks_this_turn_if_able(),
                    },
                ),
                // Rule 611.2c: a rule change, so it covers creatures that arrive later.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Target(0))),
                    effect: Box::new(Effect::player_gets(
                        PlayerRef::Target(0),
                        StaticAbility::Restriction {
                            filter: ObjectFilter::creature().you_control(),
                            restriction: Restriction::DoesntUntap,
                        },
                    )),
                },
            ]),
        )
        .with_ability(Ability::cycling("{2}"))
}
