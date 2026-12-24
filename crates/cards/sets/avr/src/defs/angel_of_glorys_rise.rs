use crate::ids::ANGEL_OF_GLORYS_RISE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Angel of Glory's Rise: Flying
// When this creature enters, exile all Zombies, then return all Human creature cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_GLORYS_RISE, "Angel of Glory's Rise", "{5}{W}{W}", &["Angel"], 4, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::permanent().subtype("Zombie"))),
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .with_type(CardType::Creature)
                            .subtype("Human"),
                    ),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]))
            .with_text("When this creature enters, exile all Zombies, then return all Human creature cards from your graveyard to the battlefield."),
        )
}
