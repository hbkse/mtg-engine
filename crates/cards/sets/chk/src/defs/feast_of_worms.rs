use crate::ids::FEAST_OF_WORMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Feast of Worms: Destroy target land. If that land was legendary, its controller sacrifices another land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEAST_OF_WORMS, "Feast of Worms", "{3}{G}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: as it last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .supertype(Supertype::Legendary),
                    },
                    Effect::PlayerSacrifices {
                        player: PlayerRef::ControllerOfTarget(0),
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .other_than_target(0),
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
}
