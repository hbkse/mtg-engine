use crate::helpers::*;
use crate::ids::PRIEST_OF_FORGOTTEN_GODS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Priest of Forgotten Gods: {T}, Sacrifice two other creatures: Any number of target players each lose 2 life and sacrifice a creature of their choice. You add {B}{B} and draw a card. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_FORGOTTEN_GODS,
        "Priest of Forgotten Gods",
        "{1}{B}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::sacrifice_permanents(creatures_you_control().other(), 2, vec![]),
            ],
            vec![TargetSpec::player().any_number()],
            Effect::seq(vec![
                // Rule 101.4: the targeted players each lose life, then all
                // sacrifice at once (choosing in turn order).
                lose(2, PlayerRef::EachTargetPlayer),
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachTargetPlayer,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Black])),
                Effect::draw(1),
            ]),
        )
        .with_text("{T}, Sacrifice two other creatures: Any number of target players each lose 2 life and sacrifice a creature of their choice. You add {B}{B} and draw a card."),
    )
}
