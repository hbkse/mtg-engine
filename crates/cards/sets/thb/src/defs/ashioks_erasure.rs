use crate::ids::ASHIOKS_ERASURE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashiok's Erasure: Flash
// When this enchantment enters, exile target spell.
// Your opponents can't cast spells with the same name as the exiled card.
// When this enchantment leaves the battlefield, return the exiled card to its owner's hand.
pub fn card() -> CardDefinition {
    let exiled_with_this = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::enchantment(ASHIOKS_ERASURE, "Ashiok's Erasure", "{2}{U}{U}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::spell()],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, exile target spell."),
        )
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().shares(
                mtg_engine_core::target::SharedQuality::Name,
                exiled_with_this(),
            ),
            casters: Who::Opponent,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![],
                Effect::ReturnToHand(Objects::Matching(exiled_with_this())),
            )
            .with_text("When this enchantment leaves the battlefield, return the exiled card to its owner's hand."),
        )
}
