use crate::ids::HUNTERS_AXE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hunter's Axe: Equipped creature gets +2/+0 and has "Whenever this creature attacks, it gains your choice of trample or deathtouch until end of turn."
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HUNTERS_AXE, "Hunter's Axe", "{G}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::when_attacks(Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::This, Trample),
                    Effect::gain_keyword(Objects::This, Deathtouch),
                ]))
                .with_text("Whenever this creature attacks, it gains your choice of trample or deathtouch until end of turn."),
            ),
        }))
}
