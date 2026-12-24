use crate::helpers::*;
use crate::ids::TWINNING_STAFF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Twinning Staff: If you would copy a spell one or more times, instead copy it that many times plus an additional time. You may choose new targets for the additional copy.
// {7}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TWINNING_STAFF, "Twinning Staff", "{3}")
        // Rules 614.1a / 707.10c: the additional copy's targets may be new
        // even when the others' can't.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::SpellCopied { by: Who::You },
            instead: Instead::plus(1),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::spell()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .you_control(),
                )],
                Effect::copy_spell(0),
            )
            .with_text("{7}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy."),
        )
}
