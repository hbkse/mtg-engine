use crate::helpers::*;
use crate::ids::REVEREND_MOTHER_JESSICA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reverend Mother Jessica: Prowess, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn twice.)
// Whenever Reverend Mother Jessica attacks, for each opponent, tap up to one target creature that player controls with lesser power and goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    // "Lesser power": less than Jessica's.
    let lesser_power = opponents_creature().max_power_amount(Amount::Plus(
        Box::new(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
        -1,
    ));
    CardDefinition::creature(REVEREND_MOTHER_JESSICA, "Reverend Mother Jessica", "{2}{U}", &["Human", "Noble", "Advisor"], 2, 2)
        .legendary()
        // Rule 702.108b: each instance triggers separately.
        .with_ability(Ability::prowess())
        .with_ability(Ability::prowess())
        .with_ability(
            // Two players: up to one creature of the one opponent.
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(lesser_power).optional()],
                Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::goad(Objects::Target(0))]),
            )
            .with_text("Whenever Reverend Mother Jessica attacks, for each opponent, tap up to one target creature that player controls with lesser power and goad it."),
        )
}
