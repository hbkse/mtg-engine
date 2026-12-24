use crate::ids::PROFANE_COMMAND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Profane Command: Choose two —
// • Target player loses X life.
// • Return target creature card with mana value X or less from your graveyard to the battlefield.
// • Target creature gets -X/-X until end of turn.
// • Up to X target creatures gain fear until end of turn. (They can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    let minus_x = || Amount::Scaled(Box::new(Amount::X), -1);
    CardDefinition::sorcery(PROFANE_COMMAND, "Profane Command", "{X}{B}{B}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::player()],
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::X,
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::X)
                        .you_own(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ),
            (
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: minus_x(),
                    toughness: minus_x(),
                },
            ),
            (
                vec![TargetSpec::creature().up_to(Amount::X)],
                Effect::gain_keyword(Objects::EachTarget, Keyword::Fear),
            ),
        ],
    )
}
