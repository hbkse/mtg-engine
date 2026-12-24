use crate::helpers::*;
use crate::ids::OVERBEING_OF_MYTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Overbeing of Myth: Overbeing of Myth's power and toughness are each equal to the number of cards in your hand.
// At the beginning of your draw step, draw an additional card.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You));
    CardDefinition::creature(
        OVERBEING_OF_MYTH,
        "Overbeing of Myth",
        "{G/U}{G/U}{G/U}{G/U}{G/U}",
        &["Spirit", "Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::You),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your draw step, draw an additional card."),
    )
}
