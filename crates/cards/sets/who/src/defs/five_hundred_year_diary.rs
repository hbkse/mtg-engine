use crate::helpers::{mana, tap_mana_ability};
use crate::ids::FIVE_HUNDRED_YEAR_DIARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Five Hundred Year Diary: Five Hundred Year Diary enters tapped.
// {T}: Add {U} for each Clue you control.
// {2}, Sacrifice Five Hundred Year Diary: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIVE_HUNDRED_YEAR_DIARY, "Five Hundred Year Diary", "{3}{U}")
        .legendary()
        .with_subtypes(&["Book", "Clue"])
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Per {
            mana: ManaType::Blue,
            filter: ObjectFilter::permanent().subtype("Clue").you_control(),
        })))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, Sacrifice Five Hundred Year Diary: Draw a card."),
        )
}
