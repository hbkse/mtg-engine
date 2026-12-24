use crate::ids::GHOST_QUARTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Ghost Quarter: {T}: Add {C}.
// {T}, Sacrifice this land: Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(GHOST_QUARTER, "Ghost Quarter")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::ForEachPlayer {
                        players: PlayerRef::ControllerOfTarget(0),
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::Search {
                                shuffle: true,
                                filter: ObjectFilter::basic_land_card_in_library(),
                                max: Amount::Fixed(1),
                                together: vec![],
                                destination: CardDestination::Battlefield,
                            }),
                        }),
                    },
                ]),
            )
            .with_text("{T}, Sacrifice this land: Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield, then shuffle."),
        )
}
