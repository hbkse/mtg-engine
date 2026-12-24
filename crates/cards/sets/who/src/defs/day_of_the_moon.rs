use crate::ids::DAY_OF_THE_MOON;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Day of the Moon: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II, III — Choose a creature card name, then goad all creatures with a name chosen for this enchantment. (Until your next turn, they attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::saga(DAY_OF_THE_MOON, "Day of the Moon", "{2}{R}").with_ability(
        Ability::chapter(
            &[1, 2, 3],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CreatureCardName),
                Effect::goad(Objects::Matching(ObjectFilter::creature().any_name_chosen())),
            ]),
        )
        .with_text("I, II, III — Choose a creature card name, then goad all creatures with a name chosen for this enchantment. (Until your next turn, they attack each combat if able and attack a player other than you if able.)"),
    )
}
