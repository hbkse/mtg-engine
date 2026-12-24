use crate::helpers::*;
use crate::ids::MARTIAL_IMPETUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Martial Impetus: Enchant creature
// Enchanted creature gets +1/+1 and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// Whenever enchanted creature attacks, each other creature that's attacking one of your opponents gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    impetus(MARTIAL_IMPETUS, "Martial Impetus", "{2}{W}", 1).with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            // "Your opponents": this Aura's controller's, whoever attacks.
            Effect::pump(
                Objects::Matching(
                    ObjectFilter::creature()
                        .attacking_player(ControllerFilter::Opponent)
                        .other_than(Objects::Triggering),
                ),
                1,
                1,
            ),
        )
        .with_text("Whenever enchanted creature attacks, each other creature that's attacking one of your opponents gets +1/+1 until end of turn."),
    )
}
