use crate::helpers::*;
use crate::ids::LINESSA_ZEPHYR_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Linessa, Zephyr Mage: {X}{U}{U}, {T}: Return target creature with mana value X to its owner's hand.
// Grandeur — Discard another card named Linessa, Zephyr Mage: Target player returns a creature they control to its owner's hand, then repeats this process for an artifact, an enchantment, and a land.
pub fn card() -> CardDefinition {
    // "Returns a [type] they control": that player chooses; an object
    // returned for one type is gone for the next.
    let step = |t: CardType| {
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: ObjectFilter::permanent()
                    .with_type(t)
                    .controlled_by_target(0),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ])
    };
    CardDefinition::creature(
        LINESSA_ZEPHYR_MAGE,
        "Linessa, Zephyr Mage",
        "{3}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{X}{U}{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().mana_value_amount(Amount::X),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{X}{U}{U}, {T}: Return target creature with mana value X to its owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().named("Linessa, Zephyr Mage"),
            )],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                step(CardType::Creature),
                step(CardType::Artifact),
                step(CardType::Enchantment),
                step(CardType::Land),
            ]),
        )
        .with_text("Grandeur — Discard another card named Linessa, Zephyr Mage: Target player returns a creature they control to its owner's hand, then repeats this process for an artifact, an enchantment, and a land."),
    )
}
