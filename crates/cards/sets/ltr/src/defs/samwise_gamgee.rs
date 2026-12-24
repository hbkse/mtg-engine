use crate::helpers::*;
use crate::ids::SAMWISE_GAMGEE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Samwise Gamgee: Whenever another nontoken creature you control enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Sacrifice three Foods: Return target historic card from your graveyard to your hand. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    let food = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control());
    CardDefinition::creature(
        SAMWISE_GAMGEE,
        "Samwise Gamgee",
        "{G}{W}",
        &["Halfling", "Peasant"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(false).other()),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        )
        .with_text("Whenever another nontoken creature you control enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    )
    .with_ability(
        Ability::activated(
            vec![food(), food(), food()],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().historic(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Sacrifice three Foods: Return target historic card from your graveyard to your hand. (Artifacts, legendaries, and Sagas are historic.)"),
    )
}
