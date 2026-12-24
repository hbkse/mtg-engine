use crate::ids::AVARICE_AMULET;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avarice Amulet: Equipped creature gets +2/+0 and has vigilance and "At the beginning of your upkeep, draw a card."
// Whenever equipped creature dies, target opponent gains control of this Equipment.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(AVARICE_AMULET, "Avarice Amulet", "{4}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(Trigger::your_upkeep(), vec![], Effect::draw(1))
                    .with_text("At the beginning of your upkeep, draw a card."),
            ),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![TargetSpec::opponent()],
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
            )
            .with_text(
                "Whenever equipped creature dies, target opponent gains control of this Equipment.",
            ),
        )
}
