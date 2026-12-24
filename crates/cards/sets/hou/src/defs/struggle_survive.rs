use crate::helpers::*;
use crate::ids::STRUGGLE_SURVIVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Struggle // Survive
// Struggle ({2}{R}, Instant): Struggle deals damage to target creature equal to the number of lands you control.
// Survive ({1}{G}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Each player shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    let id = STRUGGLE_SURVIVE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Struggle", "{2}{R}").spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            },
        ),
        CardDefinition::sorcery(id, "Survive", "{1}{G}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Matching(
                            ObjectFilter::card_in_graveyard()
                                .owned_by(ControllerFilter::ThatPlayer),
                        ),
                        position: LibraryPosition::Shuffled,
                    }),
                },
            ),
    )
}
