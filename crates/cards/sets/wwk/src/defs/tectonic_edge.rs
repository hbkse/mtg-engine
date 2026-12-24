use crate::helpers::*;
use crate::ids::TECTONIC_EDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Tectonic Edge: {T}: Add {C}.
// {1}, {T}, Sacrifice this land: Destroy target nonbasic land. Activate only if an opponent controls four or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(TECTONIC_EDGE, "Tectonic Edge")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .opponent_controls(),
                    ),
                    n: 4,
                }),
                ..ActivatedAbility::new(
                    vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .not_supertype(Supertype::Basic),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                )
            })
            .with_text("{1}, {T}, Sacrifice this land: Destroy target nonbasic land. Activate only if an opponent controls four or more lands."),
        )
}
