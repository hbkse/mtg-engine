use crate::ids::CAROM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Carom: The next 1 damage that would be dealt to target creature this turn is dealt to another target creature instead.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAROM, "Carom", "{1}{W}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::seq(vec![
            DamageShield::to(DamageTo::Target(0))
                .next(Amount::Fixed(1))
                .redirect_to(DamageTo::Target(1))
                .effect(),
            Effect::draw(1),
        ]),
    )
}
