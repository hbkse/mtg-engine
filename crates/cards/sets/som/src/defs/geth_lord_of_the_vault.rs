use crate::helpers::*;
use crate::ids::GETH_LORD_OF_THE_VAULT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Geth, Lord of the Vault: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// {X}{B}: Put target artifact or creature card with mana value X from an opponent's graveyard onto the battlefield tapped under your control. Then that player mills X cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GETH_LORD_OF_THE_VAULT,
        "Geth, Lord of the Vault",
        "{4}{B}{B}",
        &["Phyrexian", "Zombie"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(
        Ability::activated(
            vec![mana("{X}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .any_type(&[CardType::Artifact, CardType::Creature])
                    .mana_value_amount(Amount::X),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
                Effect::Mill {
                    player: PlayerRef::OwnerOfTarget(0),
                    count: Amount::X,
                },
            ]),
        )
        .with_text("{X}{B}: Put target artifact or creature card with mana value X from an opponent's graveyard onto the battlefield tapped under your control. Then that player mills X cards."),
    )
}
