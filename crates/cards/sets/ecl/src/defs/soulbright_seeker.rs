use crate::helpers::*;
use crate::ids::SOULBRIGHT_SEEKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Soulbright Seeker: As an additional cost to cast this spell, behold an Elemental or pay {2}. (To behold an Elemental, choose an Elemental you control or reveal an Elemental card from your hand.)
// {R}: Target creature you control gains trample until end of turn. If this is the third time this ability has resolved this turn, add {R}{R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULBRIGHT_SEEKER,
        "Soulbright Seeker",
        "{R}",
        &["Elemental", "Sorcerer"],
        2,
        1,
    )
    .with_ability(Ability::AdditionalCost(Cost::BeholdOrPay {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elemental"),
        mana: cost("{2}"),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Trample),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 3,
                    },
                    Effect::produce(ManaProduce::Fixed(vec![Red; 4])),
                ),
            ]),
        )
        .with_text("{R}: Target creature you control gains trample until end of turn. If this is the third time this ability has resolved this turn, add {R}{R}{R}{R}."),
    )
}
