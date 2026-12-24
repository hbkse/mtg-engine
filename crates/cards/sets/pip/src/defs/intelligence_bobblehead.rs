use crate::helpers::*;
use crate::ids::INTELLIGENCE_BOBBLEHEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Intelligence Bobblehead: {T}: Add one mana of any color.
// {5}, {T}: Draw X cards, where X is the number of Bobbleheads you control.
pub fn card() -> CardDefinition {
    let bobbleheads = count(
        ObjectFilter::permanent()
            .subtype("Bobblehead")
            .you_control(),
    );
    CardDefinition::artifact(INTELLIGENCE_BOBBLEHEAD, "Intelligence Bobblehead", "{3}")
        .with_subtypes(&["Bobblehead"])
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: bobbleheads,
                },
            )
            .with_text("{5}, {T}: Draw X cards, where X is the number of Bobbleheads you control."),
        )
}
