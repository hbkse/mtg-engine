use crate::helpers::*;
use crate::ids::PACK_RAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pack Rat: Pack Rat's power and toughness are each equal to the number of Rats you control.
// {2}{B}, Discard a card: Create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    let rats = || count(ObjectFilter::permanent().subtype("Rat").you_control());
    CardDefinition::creature(PACK_RAT, "Pack Rat", "{1}{B}", &["Rat"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: rats(),
                toughness: rats(),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::DiscardCard],
                vec![],
                token_copy(Objects::This, CopyExceptions::default()),
            )
            .with_text("{2}{B}, Discard a card: Create a token that's a copy of this creature."),
        )
}
