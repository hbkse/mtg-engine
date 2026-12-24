use crate::helpers::*;
use crate::ids::BALDURS_GATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Baldur's Gate: {T}: Add {C}.
// {2}, {T}: Add X mana of any one color, where X is the number of other Gates you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(BALDURS_GATE, "Baldur's Gate")
        .legendary()
        .with_subtypes(&["Gate"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: count(
                    ObjectFilter::permanent()
                        .subtype("Gate")
                        .you_control()
                        .other(),
                ),
            }),
        ))
}
