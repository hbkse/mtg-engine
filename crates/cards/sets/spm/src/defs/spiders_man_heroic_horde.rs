use crate::helpers::*;
use crate::ids::SPIDERS_MAN_HEROIC_HORDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Spiders-Man, Heroic Horde: Web-slinging {4}{G}{G} (You may cast this spell for {4}{G}{G} if you also return a tapped creature you control to its owner's hand.)
// When Spiders-Man enters, if they were cast using web-slinging, you gain 3 life and create two 2/1 green Spider creature tokens with reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDERS_MAN_HEROIC_HORDE,
        "Spiders-Man, Heroic Horde",
        "{1}{G}",
        &["Spider", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{4}{G}{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AlternativeCostPaid(AlternativeCost::WebSlinging),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(3),
                Effect::create_tokens(token("spm", token_ids::SPIDER_2_1_GREEN), 2),
            ]),
        )
        .with_text("When Spiders-Man enters, if they were cast using web-slinging, you gain 3 life and create two 2/1 green Spider creature tokens with reach."),
    )
}
