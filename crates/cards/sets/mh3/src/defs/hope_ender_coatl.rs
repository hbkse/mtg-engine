use crate::helpers::*;
use crate::ids::HOPE_ENDER_COATL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hope-Ender Coatl: Devoid (This card has no color.)
// Flash
// When you cast this spell, counter target spell an opponent controls unless they pay {1}.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOPE_ENDER_COATL, "Hope-Ender Coatl", "{2}{U}", &["Eldrazi", "Snake"], 2, 2)
        .devoid()
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::object(ObjectFilter::spell().opponent_controls())],
                counter_unless_pays(ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                }),
            )
            .with_text("When you cast this spell, counter target spell an opponent controls unless they pay {1}."),
        )
        .with_keywords(&[Keyword::Flying])
}
