use crate::helpers::*;
use crate::ids::SCREAMING_SHIELD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Screaming Shield: Equipped creature gets +0/+3 and has "{2}, {T}: Target player mills three cards."
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SCREAMING_SHIELD, "Screaming Shield", "{1}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::player()],
                    Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(3),
                    },
                )
                .with_text("{2}, {T}: Target player mills three cards."),
            ),
        }))
}
