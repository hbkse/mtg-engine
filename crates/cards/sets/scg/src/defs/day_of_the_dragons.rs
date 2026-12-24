use crate::helpers::*;
use crate::ids::DAY_OF_THE_DRAGONS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Day of the Dragons: When this enchantment enters, exile all creatures you control. Then create that many 5/5 red Dragon creature tokens with flying.
// When this enchantment leaves the battlefield, sacrifice all Dragons you control. Then return the exiled cards to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAY_OF_THE_DRAGONS, "Day of the Dragons", "{4}{U}{U}{U}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ExileWithSource(Objects::Matching(creatures_you_control())).named("exiled"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("scg", token_ids::DRAGON_5_5_RED),
                    Amount::named("exiled"),
                ),
            ]))
            .with_text("When this enchantment enters, exile all creatures you control. Then create that many 5/5 red Dragon creature tokens with flying."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::Matching(of_type("Dragon").you_control())),
                    Effect::put_onto_battlefield(Objects::ExiledWithThis),
                ]),
            )
            .with_text("When this enchantment leaves the battlefield, sacrifice all Dragons you control. Then return the exiled cards to the battlefield under your control."),
        )
}
