use crate::ids::RAZORGRASS_AMBUSH_RAZORGRASS_FIELD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Razorgrass Ambush: Razorgrass Ambush deals 3 damage to target attacking or blocking creature.
// // Razorgrass Field: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        RAZORGRASS_AMBUSH_RAZORGRASS_FIELD,
        "Razorgrass Ambush",
        "{1}{W}",
    )
    .spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(3, 0),
    )
    .with_modal_back_face(
        CardDefinition::land(RAZORGRASS_AMBUSH_RAZORGRASS_FIELD, "Razorgrass Field")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::White)),
    )
}
