use crate::helpers::*;
use crate::ids::CRYPT_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Crypt Champion: Double strike
// When this creature enters, each player puts a creature card with mana value 3 or less from their graveyard onto the battlefield.
// When this creature enters, sacrifice it unless {R} was spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYPT_CHAMPION,
        "Crypt Champion",
        "{3}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::when_enters(Effect::each_player_finds(
            PlayerRef::EachPlayer,
            Effect::ChooseCards {
                chooser: PlayerRef::ThatPlayer,
                from: CardSource::GraveyardOf(PlayerRef::ThatPlayer),
                filter: ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .max_mana_value(3),
                min: 1,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ))
        .with_text("When this creature enters, each player puts a creature card with mana value 3 or less from their graveyard onto the battlefield."),
    )
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(spent(ManaType::Red))),
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        ))
        .with_text("When this creature enters, sacrifice it unless {R} was spent to cast it."),
    )
}
