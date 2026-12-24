use crate::helpers::*;
use crate::ids::SETESSAN_TACTICS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Setessan Tactics: Strive — This spell costs {G} more to cast for each target beyond the first.
// Until end of turn, any number of target creatures each get +1/+1 and gain "{T}: This creature fights another target creature."
pub fn card() -> CardDefinition {
    CardDefinition::instant(SETESSAN_TACTICS, "Setessan Tactics", "{1}{G}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{G}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::GainAbility(Box::new(
                        Ability::activated(
                            vec![Cost::Tap],
                            vec![TargetSpec::object(ObjectFilter::creature().other())],
                            Effect::Fight {
                                a: Objects::This,
                                b: Objects::Target(0),
                            },
                        )
                        .with_text("{T}: This creature fights another target creature."),
                    )),
                ),
            ]),
        )
}
