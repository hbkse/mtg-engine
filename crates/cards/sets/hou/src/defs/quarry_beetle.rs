use crate::ids::QUARRY_BEETLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quarry Beetle: When this creature enters, you may return target land card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUARRY_BEETLE, "Quarry Beetle", "{4}{G}", &["Insect"], 4, 5).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Land))],
            Effect::Optional { effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))) },
        )
        .with_text("When this creature enters, you may return target land card from your graveyard to the battlefield."),
    )
}
