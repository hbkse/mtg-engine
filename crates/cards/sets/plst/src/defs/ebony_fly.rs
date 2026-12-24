use crate::helpers::*;
use crate::ids::EBONY_FLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ebony Fly: This artifact enters tapped.
// {T}: Add {C}.
// {4}: Roll a d6. Until end of turn, you may have this artifact become an X/X Insect artifact creature with flying, where X is the result.
// Whenever this artifact attacks, another target attacking creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EBONY_FLY, "Ebony Fly", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}")],
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(6, vec![]).named("result"),
                    Effect::Optional {
                        // Rule 205.1b: "becomes a [creature type] artifact
                        // creature" replaces only its creature types.
                        effect: Box::new(Effect::until_end_of_turn(
                            Objects::This,
                            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![CardType::Artifact, CardType::Creature],
                                set_subtypes: Some(vec!["Insect".into()]),
                                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                                set_base_pt_amounts: Some((
                                    Amount::named("result"),
                                    Amount::named("result"),
                                )),
                                ..Default::default()
                            }),
                        )),
                    },
                ]),
            )
            .with_text("{4}: Roll a d6. Until end of turn, you may have this artifact become an X/X Insect artifact creature with flying, where X is the result."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().other(),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("Whenever this artifact attacks, another target attacking creature gains flying until end of turn."),
        )
}
