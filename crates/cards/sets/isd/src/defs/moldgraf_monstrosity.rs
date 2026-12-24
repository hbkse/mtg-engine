use crate::helpers::*;
use crate::ids::MOLDGRAF_MONSTROSITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Moldgraf Monstrosity: Trample
// When this creature dies, exile it, then return two creature cards at random from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLDGRAF_MONSTROSITY, "Moldgraf Monstrosity", "{4}{G}{G}{G}", &["Insect"], 8, 8)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_dies(Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::ChooseAtRandom {
                    among: Objects::Matching(creature_card_in_your_graveyard()),
                    filter: creature_card_in_your_graveyard(),
                    count: 2,
                }.named("chosen"),
                Effect::put_onto_battlefield(Objects::named("chosen")),
            ]))
            .with_text("When this creature dies, exile it, then return two creature cards at random from your graveyard to the battlefield."),
        )
}
