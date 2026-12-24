use crate::ids::OZOX_THE_CLATTERING_KING;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ozox, the Clattering King: Ozox can't block.
// When Ozox dies, create Jumblebones, a legendary 2/1 black Skeleton creature token with "Jumblebones can't block" and "When Jumblebones leaves the battlefield, return target card named Ozox, the Clattering King from your graveyard to your hand."
pub fn card() -> CardDefinition {
    // Scryfall has no such token, so it's defined here (111.4).
    let jumblebones =
        CardDefinition::creature_token("Jumblebones", &[Color::Black], &["Skeleton"], 2, 1)
            .legendary()
            .with_ability(Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBlock,
            }))
            .with_ability(
                Ability::triggered(
                    Trigger::this_leaves(),
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .named("Ozox, the Clattering King")
                            .you_own(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                )
                .with_text("When Jumblebones leaves the battlefield, return target card named Ozox, the Clattering King from your graveyard to your hand."),
            );
    CardDefinition::creature(
        OZOX_THE_CLATTERING_KING,
        "Ozox, the Clattering King",
        "{2}{B}",
        &["Skeleton", "Noble"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens(jumblebones, 1),
        )
        .with_text("When Ozox dies, create Jumblebones, a legendary 2/1 black Skeleton creature token with \"Jumblebones can't block\" and \"When Jumblebones leaves the battlefield, return target card named Ozox, the Clattering King from your graveyard to your hand.\""),
    )
}
