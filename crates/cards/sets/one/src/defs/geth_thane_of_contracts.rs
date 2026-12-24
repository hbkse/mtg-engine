use crate::helpers::*;
use crate::ids::GETH_THANE_OF_CONTRACTS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Geth, Thane of Contracts: Other creatures you control get -1/-1.
// {1}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains "If this creature would leave the battlefield, exile it instead of putting it anywhere else." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GETH_THANE_OF_CONTRACTS,
        "Geth, Thane of Contracts",
        "{1}{B}{B}",
        &["Phyrexian", "Zombie"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().other(),
        power: Amount::Fixed(-1),
        toughness: Amount::Fixed(-1),
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{B}{B}"), Cost::Tap],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                Effect::exile_instead_of_leaving(Objects::named("entered")),
            ]),
        )
        .with_text("{1}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains \"If this creature would leave the battlefield, exile it instead of putting it anywhere else.\" Activate only as a sorcery."),
    )
}
