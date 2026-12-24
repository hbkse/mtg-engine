use crate::ids::FIELD_OF_RUIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Field of Ruin: {T}: Add {C}.
// {2}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. Each player searches their library for a basic land card, puts it onto the battlefield, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::land(FIELD_OF_RUIN, "Field of Ruin")
        .with_ability(Ability::tap_for_mana(
            mtg_engine_core::mana::ManaType::Colorless,
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mtg_engine_core::ability::Cost::Mana(
                        mtg_engine_core::mana::ManaCost::parse("{2}").unwrap(),
                    ),
                    mtg_engine_core::ability::Cost::Tap,
                    mtg_engine_core::ability::Cost::SacrificeThis,
                ],
                vec![mtg_engine_core::target::TargetSpec::object(
                    mtg_engine_core::target::ObjectFilter::permanent()
                        .with_type(mtg_engine_core::card::CardType::Land)
                        .not_supertype(mtg_engine_core::card::Supertype::Basic)
                        .opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::Destroy(mtg_engine_core::effect::Objects::Target(0)),
                    Effect::each_player_finds(
                        mtg_engine_core::effect::PlayerRef::EachPlayer,
                        Effect::ChooseCards {
                            chooser: mtg_engine_core::effect::PlayerRef::ThatPlayer,
                            from: mtg_engine_core::effect::CardSource::Library,
                            filter:
                                mtg_engine_core::target::ObjectFilter::basic_land_card_in_library(),
                            min: 0,
                            max: 1,
                            destination: mtg_engine_core::effect::CardDestination::Battlefield,
                            rest: mtg_engine_core::effect::RestDestination::ShuffleLibrary,
                            together: vec![],
                        },
                    ),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. Each player searches their library for a basic land card, puts it onto the battlefield, then shuffles."),
        )
}
