use crate::ids::CHANDRAS_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chandra's Phoenix: Flying. Haste. Whenever an opponent is dealt damage by a red instant or sorcery spell you control or by a red planeswalker you control, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    // The source is judged as it was as it dealt the damage: a spell on
    // the stack, or a planeswalker on the battlefield.
    let source = ObjectFilter::in_zone(FilterZone::Any)
        .you_control()
        .color(Color::Red)
        .any_of(vec![
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            ObjectFilter::permanent().with_type(CardType::Planeswalker),
        ]);
    CardDefinition::creature(
        CHANDRAS_PHOENIX,
        "Chandra's Phoenix",
        "{1}{R}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::On(EventFilter::player_dealt_damage(Who::Opponent, None).source(source)),
            None,
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Whenever an opponent is dealt damage by a red instant or sorcery spell you control or by a red planeswalker you control, return this card from your graveyard to your hand."),
    )
}
