use crate::helpers::*;
use crate::ids::BANT_SOJOURNERS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bant Sojourners: When you cycle this card and when this creature dies, you may create a 1/1 white Soldier creature token.
// Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BANT_SOJOURNERS, "Bant Sojourners", "{1}{G}{W}{U}", &["Human", "Soldier"], 2, 4)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::CycleThis,
                    Trigger::dies(ObjectFilter::attached_self()),
                ]),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(token("arb", token_ids::SOLDIER_1_1_WHITE), 1)),
                },
            )
            .with_text("When you cycle this card and when this creature dies, you may create a 1/1 white Soldier creature token."),
        )
        .with_ability(Ability::cycling("{2}{W}"))
}
