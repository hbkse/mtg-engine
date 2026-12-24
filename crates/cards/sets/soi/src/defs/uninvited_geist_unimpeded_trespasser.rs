use crate::ids::UNINVITED_GEIST_UNIMPEDED_TRESPASSER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Uninvited Geist: Skulk (This creature can't be blocked by creatures with greater power.)
// When this creature deals combat damage to a player, transform it.
// // Unimpeded Trespasser: This creature can't be blocked.
pub fn card() -> CardDefinition {
    let trespasser = CardDefinition::creature(
        UNINVITED_GEIST_UNIMPEDED_TRESPASSER,
        "Unimpeded Trespasser",
        "",
        &["Spirit"],
        3,
        3,
    )
    .with_color_indicator(&[Color::Blue])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }));
    CardDefinition::creature(
        UNINVITED_GEIST_UNIMPEDED_TRESPASSER,
        "Uninvited Geist",
        "{2}{U}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(Ability::skulk())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When this creature deals combat damage to a player, transform it."),
    )
    .with_back_face(trespasser)
}
