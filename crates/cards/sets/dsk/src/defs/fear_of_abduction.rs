use crate::ids::FEAR_OF_ABDUCTION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fear of Abduction: As an additional cost to cast this spell, exile a creature you control. Flying. When this creature enters, exile target creature an opponent controls. When this creature leaves the battlefield, put each card exiled with it into its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_ABDUCTION,
        "Fear of Abduction",
        "{4}{W}{W}",
        &["Nightmare"],
        5,
        5,
    )
    .also_type(mtg_engine_core::card::CardType::Enchantment)
    // Rule 607.2q: the card exiled paying this cost is exiled with it.
    .with_ability(Ability::AdditionalCost(mtg_engine_core::ability::Cost::ExileMatching(
        ObjectFilter::creature().you_control(),
    )))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile target creature an opponent controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ReturnToHand(Objects::ExiledWithThis),
        )
        .with_text("When this creature leaves the battlefield, put each card exiled with it into its owner's hand."),
    )
}
