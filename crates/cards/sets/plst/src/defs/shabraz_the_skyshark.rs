use crate::helpers::*;
use crate::ids::SHABRAZ_THE_SKYSHARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Shabraz, the Skyshark: Partner with Brallin, Skyshark Rider
// Flying
// Whenever you draw a card, put a +1/+1 counter on Shabraz and you gain 1 life.
// {W/U}: Target Human gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHABRAZ_THE_SKYSHARK,
        "Shabraz, the Skyshark",
        "{3}{W}{U}",
        &["Shark", "Bird"],
        3,
        3,
    )
    .legendary()
    .partner_with("Brallin, Skyshark Rider")
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::gain_life(1)]),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on Shabraz and you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/U}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Human"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{W/U}: Target Human gains flying until end of turn."),
    )
}
