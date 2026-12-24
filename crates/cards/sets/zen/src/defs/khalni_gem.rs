use crate::helpers::*;
use crate::ids::KHALNI_GEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Khalni Gem: When this artifact enters, return two lands you control to their owner's hand.
// {T}: Add two mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KHALNI_GEM, "Khalni Gem", "{4}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                    2,
                )
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]))
            .with_text(
                "When this artifact enters, return two lands you control to their owner's hand.",
            ),
        )
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::Fixed(2),
            },
            restriction: None,
            rider: None,
            persistent: false,
        }))
}
