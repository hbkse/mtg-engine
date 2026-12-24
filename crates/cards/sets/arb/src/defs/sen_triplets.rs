use crate::ids::SEN_TRIPLETS;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Sen Triplets: At the beginning of your upkeep, choose target opponent. This turn, that player can't cast spells or activate abilities and plays with their hand revealed. You may play lands and cast spells from that player's hand this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEN_TRIPLETS,
        "Sen Triplets",
        "{2}{W}{U}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::GrantPlayerAbilities {
                    about: None,
                    player: PlayerRef::Target(0),
                    abilities: vec![
                        Ability::Static(StaticAbility::CantCast {
                            spells: ObjectFilter::spell(),
                            casters: Who::You,
                        }),
                        Ability::Static(
                            StaticAbility::cant_be_activated(ObjectFilter::in_zone(
                                FilterZone::Any,
                            ))
                            .only_by(Who::You),
                        ),
                        Ability::Static(StaticAbility::PlayWithHandRevealed),
                    ],
                },
                Effect::GrantPlayerAbilities {
                    about: None,
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::MayPlay {
                        filter: ObjectFilter::card_in_hand()
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                        cast_only: false,
                        free: false,
                        once_per_type: false,
                        condition: None,
                        additional_costs: vec![],
                        life_for_mana_value: false,
                        exiled_instead_of_graveyard: false,
                    })],
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, choose target opponent. This turn, that player can't cast spells or activate abilities and plays with their hand revealed. You may play lands and cast spells from that player's hand this turn."),
    )
}
