use crate::helpers::*;
use crate::ids::CHROMATIC_ORRERY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Chromatic Orrery: You may spend mana as though it were mana of any color.
// {T}: Add {C}{C}{C}{C}{C}. {5}, {T}: Draw a card for each color among
// permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHROMATIC_ORRERY, "Chromatic Orrery", "{7}")
        .legendary()
        // Rule 609.4b: any mana, colorless included.
        .with_ability(Ability::Static(StaticAbility::spend_mana_as_though(
            None, None,
        )))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 5])),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::permanent().you_control()),
                        what: Aggregate::DistinctColors,
                    },
                },
            )
            .with_text("{5}, {T}: Draw a card for each color among permanents you control."),
        )
}
