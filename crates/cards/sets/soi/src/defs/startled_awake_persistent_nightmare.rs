use crate::helpers::*;
use crate::ids::STARTLED_AWAKE_PERSISTENT_NIGHTMARE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Startled Awake: Target opponent mills thirteen cards.
// {3}{U}{U}: Put this card from your graveyard onto the battlefield transformed. Activate only as a sorcery.
// // Persistent Nightmare: Skulk (This creature can't be blocked by creatures with greater power.)
// When this creature deals combat damage to a player, return it to its owner's hand.
pub fn card() -> CardDefinition {
    let nightmare = CardDefinition::creature(
        STARTLED_AWAKE_PERSISTENT_NIGHTMARE,
        "Persistent Nightmare",
        "",
        &["Nightmare"],
        1,
        1,
    )
    .with_color_indicator(&[Color::Blue])
    .with_ability(Ability::skulk())
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text(
            "When this creature deals combat damage to a player, return it to its owner's hand.",
        ),
    );
    CardDefinition::sorcery(
        STARTLED_AWAKE_PERSISTENT_NIGHTMARE,
        "Startled Awake",
        "{2}{U}{U}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(13),
        },
    )
    .with_ability(
        from_graveyard(
            vec![mana("{3}{U}{U}")],
            vec![],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None),
            true,
        )
        .with_text("{3}{U}{U}: Put this card from your graveyard onto the battlefield transformed. Activate only as a sorcery."),
    )
    .with_back_face(nightmare)
}
