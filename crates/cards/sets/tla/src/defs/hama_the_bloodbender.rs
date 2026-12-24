use crate::ids::HAMA_THE_BLOODBENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayTerms, PlayUntil,
    PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hama, the Bloodbender: When Hama enters, target opponent mills three cards. Exile up to one noncreature, nonland card from that player's graveyard. For as long as you control Hama, you may cast the exiled card during your turn by waterbending {X} rather than paying its mana cost, where X is its mana value. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMA_THE_BLOODBENDER,
        "Hama, the Bloodbender",
        "{2}{U/B}{U/B}{U/B}",
        &["Human", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_graveyard()
                        .not_type(CardType::Creature)
                        .not_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rules 611.2b / 118.9 / 701.67a: a permission lasting
                // while you control Hama, only during your turn, by
                // waterbending {X} (X its mana value) instead of its
                // mana cost.
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::WhileYouControlSource,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        waterbend_for_mana_value: true,
                        condition: Some(Condition::YourTurn),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("When Hama enters, target opponent mills three cards. Exile up to one noncreature, nonland card from that player's graveyard. For as long as you control Hama, you may cast the exiled card during your turn by waterbending {X} rather than paying its mana cost, where X is its mana value."),
    )
}
