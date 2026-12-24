use crate::helpers::*;
use crate::ids::HOUR_OF_ETERNITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Hour of Eternity: Exile X target creature cards from your graveyard. For each card exiled this way, create a token that's a copy of that card, except it's a 4/4 black Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOUR_OF_ETERNITY, "Hour of Eternity", "{X}{X}{U}{U}{U}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::X)],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rule 707.9b: not "in addition": the Zombie type replaces the types.
            token_copy(
                Objects::named("exiled"),
                CopyExceptions {
                    power_toughness: Some((4, 4)),
                    set_colors: Some(vec![Color::Black]),
                    set_subtypes: Some(vec!["Zombie".into()]),
                    ..Default::default()
                },
            ),
        ]),
    )
}
