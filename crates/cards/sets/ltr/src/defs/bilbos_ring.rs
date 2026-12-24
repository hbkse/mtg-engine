use crate::helpers::*;
use crate::ids::BILBOS_RING;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bilbo's Ring: During your turn, equipped creature has hexproof and can't be blocked.
// Whenever equipped creature attacks alone, you draw a card and you lose 1 life.
// Equip Halfling {1} ({1}: Attach to target Halfling you control. Equip only as a sorcery.)
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BILBOS_RING, "Bilbo's Ring", "{3}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::Restriction {
                filter: ObjectFilter::attached(),
                restriction: Restriction::CantBeBlocked,
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text(
                "Whenever equipped creature attacks alone, you draw a card and you lose 1 life.",
            ),
        )
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().subtype("Halfling"),
        })
        .with_ability(Ability::equip("{4}"))
}
