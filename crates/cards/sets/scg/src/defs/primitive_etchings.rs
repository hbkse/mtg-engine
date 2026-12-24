use crate::ids::PRIMITIVE_ETCHINGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Primitive Etchings: Reveal the first card you draw each turn. Whenever you reveal a creature card this way, draw a card.
// Rules 603.11 / 607.2h: the static ability and the triggered
// ability in its paragraph are linked.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMITIVE_ETCHINGS, "Primitive Etchings", "{2}{G}{G}")
        .with_ability(Ability::Static(
            mtg_engine_core::ability::StaticAbility::RevealFirstDrawEachTurn,
        ))
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::revealed_this_way(
                    mtg_engine_core::target::ObjectFilter::card_in_hand()
                        .with_type(mtg_engine_core::card::CardType::Creature),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you reveal a creature card this way, draw a card."),
        )
}
