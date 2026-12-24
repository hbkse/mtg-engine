use crate::helpers::{creatures_you_control, named, put_counters};
use crate::ids::ILLICIT_MASQUERADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Illicit Masquerade: Flash
// When this enchantment enters, put an impostor counter on each creature you control.
// Whenever a creature you control with an impostor counter on it dies, exile it. Return up to one other target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let impostor = || named("impostor");
    CardDefinition::enchantment(ILLICIT_MASQUERADE, "Illicit Masquerade", "{3}{B}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(put_counters(
                Objects::Matching(creatures_you_control()),
                impostor(),
                1,
            ))
            .with_text("When this enchantment enters, put an impostor counter on each creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().with_counter(impostor())),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_own()
                        .other_than(Objects::Triggering),
                )
                .optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Triggering),
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("Whenever a creature you control with an impostor counter on it dies, exile it. Return up to one other target creature card from your graveyard to the battlefield."),
        )
}
