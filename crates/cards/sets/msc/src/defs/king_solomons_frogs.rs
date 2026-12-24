use crate::helpers::*;
use crate::ids::KING_SOLOMONS_FROGS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// King Solomon's Frogs: Flash
// When King Solomon's Frogs enters, if you cast it, for each opponent, exile up to one target permanent that player controls with mana value 3 or greater. For each permanent exiled this way, its controller draws a card.
// {3}, {T}, Exile King Solomon's Frogs: You become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KING_SOLOMONS_FROGS, "King Solomon's Frogs", "{3}{W}")
        .legendary()
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::WasCast,
                vec![TargetSpec::object(ObjectFilter::permanent().opponent_controls().min_mana_value(3)).one_per_controller()],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    Effect::ForEachObject {
                        what: Objects::named("exiled"),
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::ItsController,
                            count: Amount::Fixed(1),
                        }),
                    },
                ]),
            )
            .with_text("When King Solomon's Frogs enters, if you cast it, for each opponent, exile up to one target permanent that player controls with mana value 3 or greater. For each permanent exiled this way, its controller draws a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::become_monarch(PlayerRef::Controller),
            )
            .with_text("{3}, {T}, Exile King Solomon's Frogs: You become the monarch."),
        )
}
