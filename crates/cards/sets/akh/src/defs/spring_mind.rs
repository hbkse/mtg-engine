use crate::ids::SPRING_MIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Spring // Mind
// Spring ({2}{G}, Sorcery): Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Mind ({4}{U}{U}, Instant): Aftermath (Cast this spell only from your graveyard. Then exile it.) Draw two cards.
pub fn card() -> CardDefinition {
    let id = SPRING_MIND;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Spring", "{2}{G}").spell(
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        ),
        CardDefinition::instant(id, "Mind", "{4}{U}{U}")
            .with_ability(Ability::aftermath())
            .spell(vec![], Effect::draw(2)),
    )
}
