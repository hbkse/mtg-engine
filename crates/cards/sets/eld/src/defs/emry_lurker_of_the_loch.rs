use crate::ids::EMRY_LURKER_OF_THE_LOCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emry, Lurker of the Loch: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// When Emry enters, mill four cards.
// {T}: Choose target artifact card in your graveyard. You may cast that card this turn. (You still pay its costs. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMRY_LURKER_OF_THE_LOCH,
        "Emry, Lurker of the Loch",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        1,
        2,
    )
    .legendary()
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    ))
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("When Emry enters, mill four cards."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )],
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: Default::default(),
            },
        )
        .with_text("{T}: Choose target artifact card in your graveyard. You may cast that card this turn. (You still pay its costs. Timing rules still apply.)"),
    )
}
