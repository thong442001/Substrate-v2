#![cfg_attr(not(feature = "std"), no_std)]

use frame::prelude::*;

pub use pallet::*;

#[frame::pallet]
pub mod pallet {
	use super::*;
	//use frame::{prelude::*, token::currency};

	/// Configure the pallet by specifying the parameters and types on which it depends.
	#[pallet::config]
	pub trait Config: frame_system::Config {
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
	}

	#[pallet::pallet]
	pub struct Pallet<T>(_);

	#[derive(
		Encode, Decode, MaxEncodedLen, TypeInfo, CloneNoBound, PartialEqNoBound, DefaultNoBound,
	)]
	#[scale_info(skip_type_params(T))]
	pub struct CompositeStruct<T: Config> {
		//pub(crate) block_number: BlockNumberFor<T>,
		pub block_number: BlockNumberFor<T>,
	}

	#[pallet::storage]
	#[pallet::getter(fn something)]
	pub type Something<T: Config> = StorageValue<_, CompositeStruct<T>>;

	#[pallet::storage]
	#[pallet::getter(fn number)]
	pub type Number<T: Config> = StorageValue<_, u32>;

	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		/// We usually use passive tense for events.
		SomethingStored { block_number: BlockNumberFor<T>, who: T::AccountId },
	}

	#[pallet::error]
	pub enum Error<T> {
		NoneValue,
		StorageOverflow,
	}

	#[pallet::hooks]
	impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {}

	#[pallet::call]
	impl<T: Config> Pallet<T> {

		#[pallet::call_index(0)]
		#[pallet::weight(Weight::from_parts(10_000, 0) + T::DbWeight::get().writes(1))]
		pub fn do_something(origin: OriginFor<T>, bn: u32) -> DispatchResultWithPostInfo {

			let who = ensure_signed(origin)?;

			let block_number: BlockNumberFor<T> = bn.into();

			// Update storage.
			<Something<T>>::put(CompositeStruct { block_number });

			// Emit an event.
			Self::deposit_event(Event::SomethingStored { block_number, who });

			// Return a successful [`DispatchResultWithPostInfo`] or [`DispatchResult`].
			Ok(().into())
		}

	}
	
}

// helper functions
impl<T: Config> Pallet<T> {
	
	// Đọc storage – trả Option<u32>
	// pub fn something() -> Option<u32> {
	// 	Something::<T>::get().map(|s| s.block_number.saturated_into().into())
	// }

	// Ghi storage – cập nhật block_number
	pub fn update_storage(new_value: u32) -> DispatchResult {
		Something::<T>::put(CompositeStruct { 
			block_number: new_value.into() 
		});
		Ok(())
	}
}

pub trait ConfigHelper {
	fn get_something() -> Option<u32>;
	fn set_something(new_value: u32) -> DispatchResult;
}

impl <T: Config> ConfigHelper for Pallet<T> {
	
	// Đọc storage – trả Option<u32>
	fn get_something() -> Option<u32> {
		Something::<T>::get().map(|s| s.block_number.into().as_u32())
	}

	// Ghi storage – cập nhật block_number
	fn set_something(new_value: u32) -> DispatchResult {
		Something::<T>::put(CompositeStruct { 
			block_number: new_value.into() 
		});
		Ok(())
	}
	
}