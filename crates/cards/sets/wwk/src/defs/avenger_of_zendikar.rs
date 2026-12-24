use crate::helpers::*;
use crate::ids::AVENGER_OF_ZENDIKAR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Avenger of Zendikar: When this creature enters, create a 0/1 green Plant creature token for each land you control.
// Landfall — Whenever a land you control enters, you may put a +1/+1 counter on each Plant creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVENGER_OF_ZENDIKAR, "Avenger of Zendikar", "{5}{G}{G}", &["Elemental"], 5, 5)
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("wwk", token_ids::PLANT_0_1_GREEN),
                count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ))
            .with_text("When this creature enters, create a 0/1 green Plant creature token for each land you control."),
        )
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::Matching(ObjectFilter::creature().you_control().subtype("Plant")),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may put a +1/+1 counter on each Plant creature you control."),
        )
}
