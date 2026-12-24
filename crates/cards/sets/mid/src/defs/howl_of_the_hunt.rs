use crate::ids::HOWL_OF_THE_HUNT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Howl of the Hunt: Flash
// Enchant creature
// When this Aura enters, if enchanted creature is a Wolf or Werewolf, untap that creature.
// Enchanted creature gets +2/+2 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::aura(HOWL_OF_THE_HUNT, "Howl of the Hunt", "{2}{G}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Matches {
                    what: Objects::Attached,
                    filter: ObjectFilter::creature().subtype("Wolf").subtype("Werewolf"),
                },
                vec![],
                Effect::Untap(Objects::Attached),
            )
            .with_text("When this Aura enters, if enchanted creature is a Wolf or Werewolf, untap that creature."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        }))
}
