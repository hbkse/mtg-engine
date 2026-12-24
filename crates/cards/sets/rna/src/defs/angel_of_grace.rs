use crate::helpers::*;
use crate::ids::ANGEL_OF_GRACE;
use mtg_engine_core::ability::{
    Ability, Cost, Instead, Keyword, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Angel of Grace: Flash
// Flying
// When this creature enters, until end of turn, damage that would reduce your life total to less than 1 reduces it to 1 instead.
// {4}{W}{W}, Exile this card from your graveyard: Your life total becomes 10.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_GRACE,
        "Angel of Grace",
        "{3}{W}{W}",
        &["Angel"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::grant_player_abilities(vec![Ability::Static(
            StaticAbility::Replace {
                event: ProposedEvent::damage_to_player(Who::You, None, None),
                instead: Instead::ReducesLifeTotalTo(1),
            },
        )]))
        .with_text("When this creature enters, until end of turn, damage that would reduce your life total to less than 1 reduces it to 1 instead."),
    )
    .with_ability(
        from_graveyard(
            vec![mana("{4}{W}{W}"), Cost::ExileThis],
            vec![],
            Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(10),
            },
            false,
        )
        .with_text("{4}{W}{W}, Exile this card from your graveyard: Your life total becomes 10."),
    )
}
