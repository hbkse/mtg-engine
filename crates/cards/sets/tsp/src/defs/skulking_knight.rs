use crate::ids::SKULKING_KNIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skulking Knight: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULKING_KNIGHT,
        "Skulking Knight",
        "{2}{B}",
        &["Zombie", "Knight"],
        3,
        3,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
}
