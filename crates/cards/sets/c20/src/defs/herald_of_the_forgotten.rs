use crate::helpers::*;
use crate::ids::HERALD_OF_THE_FORGOTTEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Herald of the Forgotten: Flying
// When this creature enters, if you cast it, return any number of target permanent cards with cycling abilities from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERALD_OF_THE_FORGOTTEN, "Herald of the Forgotten", "{6}{W}{W}", &["Cat", "Beast"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::WasCast,
                vec![TargetSpec::object(
                    permanent_card(FilterZone::graveyard())
                        .you_own()
                        .with_keyword_ability(KeywordAbility::Cycling, true),
                )
                .any_number()],
                Effect::put_onto_battlefield(Objects::EachTarget),
            )
            .with_text("When this creature enters, if you cast it, return any number of target permanent cards with cycling abilities from your graveyard to the battlefield."),
        )
}
