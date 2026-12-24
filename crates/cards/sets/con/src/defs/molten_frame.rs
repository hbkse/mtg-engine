use crate::ids::MOLTEN_FRAME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Molten Frame: Destroy target artifact creature.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOLTEN_FRAME, "Molten Frame", "{1}{R}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
