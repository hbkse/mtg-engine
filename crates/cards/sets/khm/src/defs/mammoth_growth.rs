use crate::ids::MAMMOTH_GROWTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mammoth Growth: Target creature gets +4/+4 until end of turn.
// Foretell {G} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAMMOTH_GROWTH, "Mammoth Growth", "{2}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
        .with_ability(Ability::foretell("{G}"))
}
