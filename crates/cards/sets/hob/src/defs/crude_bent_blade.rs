use crate::ids::CRUDE_BENT_BLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crude Bent Blade: When this Equipment enters, target opponent sacrifices a creature of their choice.
// Equipped creature gets +2/+1.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CRUDE_BENT_BLADE, "Crude Bent Blade", "{2}{B}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this Equipment enters, target opponent sacrifices a creature of their choice."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
