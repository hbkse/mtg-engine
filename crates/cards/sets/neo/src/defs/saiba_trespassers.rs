use crate::helpers::*;
use crate::ids::SAIBA_TRESPASSERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saiba Trespassers: Channel — {3}{U}, Discard this card: Tap up to two target creatures you don't control. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAIBA_TRESPASSERS,
        "Saiba Trespassers",
        "{4}{U}",
        &["Moonfolk", "Rogue"],
        3,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}"), Cost::DiscardThis],
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())
                .up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        )
        .with_text("Channel — {3}{U}, Discard this card: Tap up to two target creatures you don't control. Those creatures don't untap during their controller's next untap step."),
    )
}
