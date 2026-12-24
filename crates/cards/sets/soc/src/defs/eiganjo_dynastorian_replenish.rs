use crate::ids::EIGANJO_DYNASTORIAN_REPLENISH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Eiganjo Dynastorian: Vigilance
// Whenever you attack with two or more creatures, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Replenish: Return all enchantment cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIGANJO_DYNASTORIAN_REPLENISH,
        "Eiganjo Dynastorian",
        "{2}{W}",
        &["Fox", "Advisor"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 2),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text(
            "Whenever you attack with two or more creatures, this creature becomes prepared.",
        ),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(EIGANJO_DYNASTORIAN_REPLENISH, "Replenish", "{3}{W}").spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )),
        ),
    )
}
