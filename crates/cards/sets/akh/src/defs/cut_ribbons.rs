use crate::ids::CUT_RIBBONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Cut // Ribbons
// Cut ({1}{R}, Sorcery): Cut deals 4 damage to target creature.
// Ribbons ({X}{B}{B}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Each opponent loses X life.
pub fn card() -> CardDefinition {
    let id = CUT_RIBBONS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Cut", "{1}{R}")
            .spell(vec![TargetSpec::creature()], Effect::damage(4, 0)),
        CardDefinition::sorcery(id, "Ribbons", "{X}{B}{B}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::X,
                },
            ),
    )
}
