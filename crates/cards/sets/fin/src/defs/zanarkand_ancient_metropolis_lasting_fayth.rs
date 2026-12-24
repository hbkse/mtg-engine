use crate::helpers::*;
use crate::ids::ZANARKAND_ANCIENT_METROPOLIS_LASTING_FAYTH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Zanarkand, Ancient Metropolis: This land enters tapped.
// {T}: Add {G}.
// // Lasting Fayth: Create a 1/1 colorless Hero creature token. Put a +1/+1 counter on it for each land you control. (Then exile this card. You may play the land later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::land(
        ZANARKAND_ANCIENT_METROPOLIS_LASTING_FAYTH,
        "Zanarkand, Ancient Metropolis",
    )
    .with_subtypes(&["Town"])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_adventure(
        CardDefinition::sorcery(
            ZANARKAND_ANCIENT_METROPOLIS_LASTING_FAYTH,
            "Lasting Fayth",
            "{4}{G}{G}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fin", token_ids::HERO_1_1_COLORLESS), 1)
                    .named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                },
            ]),
        ),
    )
}
