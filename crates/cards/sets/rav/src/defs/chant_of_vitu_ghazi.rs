use crate::ids::CHANT_OF_VITU_GHAZI;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Chant of Vitu-Ghazi: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Prevent all damage that would be dealt by creatures this turn. You gain life equal to the damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANT_OF_VITU_GHAZI, "Chant of Vitu-Ghazi", "{6}{W}{W}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![],
            // Rule 615.9: judged as each creature would deal the damage;
            // the life is gained each time the shield prevents damage.
            DamageShield {
                any_recipient: true,
                ..DamageShield::to(DamageTo::Several(vec![]))
            }
            .from_sources(ObjectFilter::creature())
            .then(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            })
            .effect(),
        )
}
