use crate::helpers::*;
use crate::ids::REVIVAL_REVENGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Revival // Revenge
// Revival ({W/B}{W/B}, Sorcery): Return target creature card with mana value 3 or less from your graveyard to the battlefield.
// Revenge ({4}{W}{B}, Sorcery): Double your life total. Target opponent loses half their life, rounded up.
pub fn card() -> CardDefinition {
    let id = REVIVAL_REVENGE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Revival", "{W/B}{W/B}").spell(
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Revenge", "{4}{W}{B}").spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::LifeOf(PlayerRef::Controller)), 2),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Target(0))),
                        round_up: true,
                    },
                },
            ]),
        ),
    )
}
