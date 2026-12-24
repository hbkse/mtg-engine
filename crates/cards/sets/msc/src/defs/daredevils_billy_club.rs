use crate::ids::DAREDEVILS_BILLY_CLUB;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daredevil's Billy Club: When this Equipment enters, it deals 2 damage to any target and 1 damage to you.
// Equipped creature gets +1/+0 and has menace. (It can't be blocked except by two or more creatures.)
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        DAREDEVILS_BILLY_CLUB,
        "Daredevil's Billy Club",
        "{1}{R}",
        "{2}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(2)),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(1)),
                ],
            ),
        )
        .with_text(
            "When this Equipment enters, it deals 2 damage to any target and 1 damage to you.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
}
