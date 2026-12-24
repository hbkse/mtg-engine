use crate::helpers::*;
use crate::ids::RED_SUNS_TWILIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Red Sun's Twilight: Destroy up to X target artifacts. If X is 5 or more, for each artifact destroyed this way, create a token that's a copy of it. Those tokens gain haste. Exile them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RED_SUNS_TWILIGHT, "Red Sun's Twilight", "{X}{R}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)).up_to_x()],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget).named("destroyed"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                Effect::seq(vec![
                    // Rule 608.2h: each destroyed artifact as it last
                    // existed on the battlefield.
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("destroyed"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
                    }
                    .named("created"),
                    // "Those tokens gain haste": after they're created, not
                    // part of their copiable values (ruling; 707.2).
                    Effect::Continuous {
                        what: Objects::named("created"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::Haste,
                        ))),
                        until_end_of_turn: false,
                    },
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            ),
        ]),
    )
}
