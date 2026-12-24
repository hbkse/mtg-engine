use crate::helpers::*;
use crate::ids::THOR_GOD_OF_THUNDER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayTerms, PlayUntil, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thor, God of Thunder: Flying
// When Thor enters, exile target Equipment, instant, or sorcery card from your graveyard. Until the end of your next turn, you may play that card.
// Whenever you cast a noncreature spell, Thor deals damage equal to that spell's mana value to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOR_GOD_OF_THUNDER,
        "Thor, God of Thunder",
        "{3}{R}{R}",
        &["God", "Warrior", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_control().any_of(vec![
                    ObjectFilter::card_in_graveyard().subtype("Equipment"),
                    ObjectFilter::card_in_graveyard().any_type(&[Instant, Sorcery]),
                ]),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("When Thor enters, exile target Equipment, instant, or sorcery card from your graveyard. Until the end of your next turn, you may play that card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Whenever you cast a noncreature spell, Thor deals damage equal to that spell's mana value to any target."),
    )
}
