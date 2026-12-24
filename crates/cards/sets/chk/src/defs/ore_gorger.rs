use crate::helpers::*;
use crate::ids::ORE_GORGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ore Gorger: Whenever you cast a Spirit or Arcane spell, you may destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORE_GORGER, "Ore Gorger", "{3}{R}{R}", &["Spirit"], 3, 1).with_ability(
        Ability::triggered(
            you_cast_spirit_or_arcane(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text(
            "Whenever you cast a Spirit or Arcane spell, you may destroy target nonbasic land.",
        ),
    )
}
