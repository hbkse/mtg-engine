use crate::ids::TEMPLE_OF_THE_DRAGON_QUEEN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Temple of the Dragon Queen: As this land enters, you may reveal a Dragon card from your hand. This land enters tapped unless you revealed a Dragon card this way or you control a Dragon.
// As this land enters, choose a color.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::land(TEMPLE_OF_THE_DRAGON_QUEEN, "Temple of the Dragon Queen")
        .with_ability(Ability::Static(StaticAbility::BeholdOrEntersTapped {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
        }))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(crate::helpers::tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor {
                count: mtg_engine_core::effect::Amount::Fixed(1),
            },
        )))
}
