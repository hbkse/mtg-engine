use crate::ids::ROWEN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rowen: Reveal the first card you draw each turn. Whenever you reveal a basic land card this way, draw a card.
// Rules 603.11 / 607.2h: the static ability and the triggered ability in its
// paragraph are linked.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROWEN, "Rowen", "{2}{G}{G}")
        .with_ability(Ability::Static(StaticAbility::RevealFirstDrawEachTurn))
        .with_ability(
            Ability::triggered(
                Trigger::revealed_this_way(
                    ObjectFilter::card_in_hand()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you reveal a basic land card this way, draw a card."),
        )
}
