use crate::ids::MISCHIEVOUS_CATGEIST_CATLIKE_CURIOSITY;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Mischievous Catgeist: Whenever this creature deals combat damage to a player, draw a card.
// Disturb {2}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Catlike Curiosity: Enchant creature
// Enchanted creature has "Whenever this creature deals combat damage to a player, draw a card."
// If Catlike Curiosity would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    let draw = || {
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card.")
    };
    CardDefinition::creature(
        MISCHIEVOUS_CATGEIST_CATLIKE_CURIOSITY,
        "Mischievous Catgeist",
        "{1}{U}",
        &["Cat", "Spirit"],
        1,
        1,
    )
    .with_ability(draw())
    .with_ability(Ability::disturb("{2}{U}"))
    .with_back_face(
        CardDefinition::aura(
            MISCHIEVOUS_CATGEIST_CATLIKE_CURIOSITY,
            "Catlike Curiosity",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(draw()),
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
